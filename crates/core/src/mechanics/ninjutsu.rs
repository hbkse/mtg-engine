//! Ninjutsu (rule 702.49): "Ninjutsu [cost]" means "[Cost], Reveal this
//! card from your hand, Return an unblocked attacking creature you control
//! to its owner's hand: Put this card onto the battlefield from your hand
//! tapped and attacking", an activated ability that functions only while
//! the card is in a player's hand (702.49a).
//!
//! Its activated form comes from [`activated_form`] (extension points
//! `mechanics::activated_form` / `functions_only_from_hand`), all existing
//! vocabulary: the reveal is `Cost::RevealThis` (the card stays revealed
//! until the ability leaves the stack, 702.49b), the creature returned is a
//! `Cost::ReturnMatching` of an unblocked attacker (509.1h: only once
//! blockers are declared), which makes it among the objects that paid the
//! cost, and the effect puts the card onto the battlefield tapped, then
//! into combat attacking what the returned creature was attacking
//! (`Effect::PutIntoCombatAttackingAs`, 702.49c / 508.4: it was never
//! declared as an attacker).
//!
//! Commander ninjutsu (702.49d, `Ability::CommanderNinjutsu`) is the same
//! ability functioning while the card is in the command zone too: its form
//! is also `ActivatedAbility::from_command`, and the card is revealed and
//! put onto the battlefield from either zone.
//!
//! Effects name ninjutsu abilities as a class with
//! `ActivatedKeyword::Ninjutsu` (the activated form of an
//! `Ability::Ninjutsu` or its variant, printed or granted): "ninjutsu abilities you
//! activate cost {1} less" is `StaticAbility::KeywordAbilitiesCostLess`,
//! "whenever you activate a ninjutsu ability" an `AbilityActivated` event
//! with `EventPredicate::KeywordAbility`.

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::effect::{Effect, Objects};
use crate::mana::ManaCost;
use crate::target::{FilterZone, ObjectFilter};

impl Ability {
    /// Ninjutsu [cost] (rule 702.49a).
    pub fn ninjutsu(cost: &str) -> Ability {
        Ability::Ninjutsu(ManaCost::parse(cost).expect("bad ninjutsu cost"))
    }

    /// Commander ninjutsu [cost] (rule 702.49d).
    pub fn commander_ninjutsu(cost: &str) -> Ability {
        Ability::CommanderNinjutsu(ManaCost::parse(cost).expect("bad ninjutsu cost"))
    }
}

/// Rule 702.49a: ninjutsu functions only while the card is in a player's
/// hand; commander ninjutsu in the command zone too (702.49d,
/// `ActivatedAbility::from_command`).
pub(crate) fn functions_only_from_hand(ability: &Ability) -> bool {
    matches!(
        ability,
        Ability::Ninjutsu(_) | Ability::CommanderNinjutsu(_)
    )
}

/// Rule 702.49a: "[Cost], Reveal this card from your hand, Return an
/// unblocked attacking creature you control to its owner's hand: Put this
/// card onto the battlefield from your hand tapped and attacking"; 702.49c:
/// attacking what the returned creature was attacking; 702.49d: commander
/// ninjutsu reveals and puts it from the hand or the command zone.
pub fn activated_form(ability: &Ability) -> Option<ActivatedAbility> {
    let (cost, name, from_command) = match ability {
        Ability::Ninjutsu(cost) => (cost, "Ninjutsu", false),
        Ability::CommanderNinjutsu(cost) => (cost, "Commander ninjutsu", true),
        _ => return None,
    };
    // The card itself, only while it's still where it was: a card that left
    // is a new object (400.7).
    let this_card = match from_command {
        true => ObjectFilter::in_zone(FilterZone::Any).this(),
        false => ObjectFilter::card_in_hand().this(),
    };
    Some(ActivatedAbility {
        text: Some(format!("{name} {cost}")),
        from_command,
        ..ActivatedAbility::new(
            vec![
                Cost::Mana(cost.clone()),
                Cost::RevealThis,
                Cost::return_permanent(
                    ObjectFilter::creature()
                        .you_control()
                        .attacking()
                        .unblocked(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(this_card),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }
                .named("entered"),
                Effect::PutIntoCombatAttackingAs {
                    what: Objects::named("entered"),
                    like: Objects::PaidForCost,
                },
            ]),
        )
    })
}
