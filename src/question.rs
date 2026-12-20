//! Stable identities for modal choices.
use crate::{
    Content, Dialog, Error, Outcome, Style,
    presentation::{self, Control, Spec},
};
use fltk::window::Window;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Regular,
    Cancel,
    Destructive,
}

/// A typed action. Only the ID is returned to the caller. Labels may repeat.
pub struct Action<A> {
    id: A,
    label: String,
    role: Role,
}
impl<A> Action<A> {
    /// An ordinary action.
    pub fn new(id: A, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            role: Role::Regular,
        }
    }
    /// The safe way out. Pressing it explicitly returns its ID.
    pub fn cancel(id: A, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            role: Role::Cancel,
        }
    }
    /// An irreversible action. It cannot be the initial default.
    pub fn destructive(id: A, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            role: Role::Destructive,
        }
    }
}

/// A question with named actions. Escape, closing and owner loss always
/// yield [`Outcome::Dismissed`], regardless of the initial focus.
///
/// ```no_run
/// # use fltk::{window::Window,prelude::*};
/// # fn example(owner:&Window) -> Result<(),fltk_dialogs::Error> {
/// use fltk_dialogs::{Action, Outcome, Question};
/// #[derive(PartialEq, Eq)]
/// enum Answer { Keep, Remove }
/// Question::new("Remove entry", "Remove this item permanently?", [
///     Action::destructive(Answer::Remove, "Remove"),
///     Action::cancel(Answer::Keep, "Keep"),
/// ], Answer::Keep).show(owner, |out| {
///     if matches!(out, Outcome::Accepted(Answer::Remove)) {
///         println!("Explicit confirmation");
///     }
/// })?;
/// # Ok(()) }
/// ```
pub struct Question<A> {
    title: String,
    message: Content,
    actions: Vec<Action<A>>,
    initial: A,
    style: Style,
}
impl<A: Eq + 'static> Question<A> {
    /// Supply two or three distinct IDs, exactly one Cancel action and the ID that
    /// should receive focus. A destructive default is rejected.
    pub fn new(
        title: impl Into<String>,
        message: impl Into<Content>,
        actions: impl IntoIterator<Item = Action<A>>,
        initial: A,
    ) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            actions: actions.into_iter().collect(),
            initial,
            style: Style::light(),
        }
    }
    /// Override this dialog's appearance.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    fn prepare(self) -> Result<(Spec, Vec<A>), Error> {
        if !(2..=3).contains(&self.actions.len())
            || self
                .actions
                .iter()
                .filter(|a| a.role == Role::Cancel)
                .count()
                != 1
            || self
                .actions
                .iter()
                .enumerate()
                .any(|(i, a)| self.actions[..i].iter().any(|b| b.id == a.id))
            || !self
                .actions
                .iter()
                .any(|a| a.id == self.initial && a.role != Role::Destructive)
        {
            return Err(Error::InvalidActions);
        }
        let (ids, controls) = self
            .actions
            .into_iter()
            .map(|a| {
                let initial = a.id == self.initial;
                (
                    a.id,
                    Control {
                        label: a.label,
                        role: a.role,
                        initial,
                    },
                )
            })
            .unzip();
        Ok((
            Spec {
                title: self.title,
                message: self.message,
                style: self.style,
                controls,
            },
            ids,
        ))
    }
    /// Validate before presentation. The callback runs once on the FLTK thread
    /// after retirement and never runs for a rejected request.
    pub fn show(
        self,
        owner: &Window,
        done: impl FnOnce(Outcome<A>) + 'static,
    ) -> Result<Dialog, Error> {
        let (spec, ids) = self.prepare()?;
        presentation::show(
            owner,
            spec,
            Box::new(move |result| done(resolve(ids, result))),
        )
    }
}

fn resolve<A>(ids: Vec<A>, result: Outcome<usize>) -> Outcome<A> {
    match result {
        Outcome::Accepted(key) => ids
            .into_iter()
            .nth(key)
            .map_or(Outcome::Dismissed, Outcome::Accepted),
        Outcome::Dismissed => Outcome::Dismissed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permuting_repeated_labels_keeps_action_identity() {
        for reverse in [true, false] {
            let mut actions = [Action::cancel(7, "Same"), Action::destructive(13, "Same")];
            if reverse {
                actions.reverse();
            }
            let (spec, ids) = Question::new("Title", "Text", actions, 7)
                .prepare()
                .unwrap();
            for (key, button) in spec.controls.iter().enumerate() {
                assert_eq!(button.initial, button.role == Role::Cancel);
                let answer = resolve(ids.clone(), Outcome::Accepted(key));
                assert!(
                    answer == Outcome::Accepted(if button.role == Role::Cancel { 7 } else { 13 })
                );
            }
            assert!(resolve(ids, Outcome::Accepted(8)) == Outcome::Dismissed);
        }
    }
    #[test]
    fn three_distinct_actions_can_share_one_label_in_any_order() {
        for shift in 0..3 {
            let mut actions = [
                Action::cancel(1, "Same"),
                Action::destructive(2, "Same"),
                Action::new(3, "Same"),
            ];
            actions.rotate_left(shift);
            let (spec, ids) = Question::new("Example", "Text", actions, 1)
                .prepare()
                .unwrap();
            assert!(resolve(ids.clone(), Outcome::Dismissed) == Outcome::Dismissed);
            for (key, control) in spec.controls.iter().enumerate() {
                let id = match control.role {
                    Role::Regular => 3,
                    Role::Destructive => 2,
                    Role::Cancel => 1,
                };
                assert!(resolve(ids.clone(), Outcome::Accepted(key)) == Outcome::Accepted(id));
            }
        }
        let too_many = [
            Action::cancel(1, "Back"),
            Action::new(2, "One"),
            Action::new(3, "Two"),
            Action::new(4, "Three"),
        ];
        assert!(
            Question::new("Example", "Text", too_many, 1)
                .prepare()
                .is_err()
        );
    }
    #[test]
    fn invalid_defaults_and_ambiguous_ids_never_reach_fltk() {
        for (cancel, other, initial) in [(1, 1, 1), (1, 2, 2), (1, 2, 3)] {
            let item = Question::new(
                "T",
                "M",
                [
                    Action::cancel(cancel, "Back"),
                    Action::destructive(other, "Remove"),
                ],
                initial,
            );
            assert!(matches!(item.prepare(), Err(Error::InvalidActions)));
        }
        let no_cancel = Question::new("T", "M", [Action::new(1, "A"), Action::new(2, "B")], 2);
        assert!(no_cancel.prepare().is_err());
    }
}
