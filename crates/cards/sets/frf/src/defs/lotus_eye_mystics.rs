use crate::ids::LOTUS_EYE_MYSTICS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lotus-Eye Mystics: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, return target enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOTUS_EYE_MYSTICS,
        "Lotus-Eye Mystics",
        "{3}{W}",
        &["Human", "Monk"],
        3,
        2,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Enchantment),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target enchantment card from your graveyard to your hand."),
    )
}
