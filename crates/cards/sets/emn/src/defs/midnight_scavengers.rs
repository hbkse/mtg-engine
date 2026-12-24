use crate::ids::{CHITTERING_HOST, GRAF_RATS, MIDNIGHT_SCAVENGERS};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Midnight Scavengers: When this creature enters, you may return target creature card with mana value 3 or less from your graveyard to your hand.
// (Melds with Graf Rats.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIDNIGHT_SCAVENGERS,
        "Midnight Scavengers",
        "{4}{B}",
        &["Human", "Rogue"],
        3,
        3,
    )
    .melds_with(GRAF_RATS, CHITTERING_HOST)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with(Predicate::Type(vec![CardType::Creature]))
                    .max_mana_value(3),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target creature card with mana value 3 or less from your graveyard to your hand."),
    )
}
