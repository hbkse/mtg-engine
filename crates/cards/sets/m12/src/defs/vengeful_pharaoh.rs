use crate::helpers::*;
use crate::ids::VENGEFUL_PHARAOH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vengeful Pharaoh: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Whenever combat damage is dealt to you or a planeswalker you control, if this card is in your graveyard, destroy target attacking creature, then put this card on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_PHARAOH,
        "Vengeful Pharaoh",
        "{2}{B}{B}{B}",
        &["Zombie"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        // Rule 113.6k: it works from the graveyard; 603.2c: once for
        // each recipient (you, each planeswalker) dealt combat damage at the
        // same time (ruling: two triggers for you and a planeswalker); 603.4: an intervening "if".
        Ability::triggered_from_graveyard(
            Trigger::AnyOf(vec![
                Trigger::player_dealt_damage(Who::You, Some(true)),
                Trigger::On(
                    EventFilter::new(EventKind::RecipientDealtDamage)
                        .with(EventPredicate::Combat(true))
                        .object(planeswalker().you_control()),
                ),
            ]),
            Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::card_in_graveyard().you_own().this(),
            }),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Top,
                },
            ]),
        )
        .with_text("Whenever combat damage is dealt to you or a planeswalker you control, if this card is in your graveyard, destroy target attacking creature, then put this card on top of your library."),
    )
}
