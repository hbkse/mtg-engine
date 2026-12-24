//! Populate (rule 701.36): a keyword action built from a choice and a token
//! copy; nothing in the engine knows about it.
//!
//! 701.36a: "To populate means to choose a creature token you control and
//! create a token that's a copy of that creature token." The token is
//! chosen as the effect resolves (it isn't targeted). 701.36b: with no
//! creature token, nothing is created.

use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::target::ObjectFilter;

impl Effect {
    /// "Populate" (rule 701.36a).
    pub fn populate() -> Effect {
        Effect::seq(vec![choose_token(), copy_chosen(false)])
    }

    /// "Populate. The token enters tapped and attacking" (rules 701.36a,
    /// 508.4).
    pub fn populate_tapped_and_attacking() -> Effect {
        Effect::seq(vec![
            choose_token(),
            copy_chosen(true).named("created"),
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ])
    }
}

fn choose_token() -> Effect {
    Effect::choose_objects(
        PlayerRef::Controller,
        ObjectFilter::creature().you_control().token(true),
        1,
    )
    .named("chosen")
}

/// Rules 701.36a / 707.2: a copy of the chosen token.
fn copy_chosen(tapped: bool) -> Effect {
    Effect::CreateTokenCopies {
        tapped,
        of: Objects::named("chosen"),
        count: Amount::Fixed(1),
        extra: vec![],
        extra_subtypes: vec![],
        player: None,
        except: Default::default(),
        attached_to: None,
    }
}
