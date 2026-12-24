use crate::ids::ASPECT_OF_LAMPREY;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aspect of Lamprey: Enchant creature you control
// When this Aura enters, target opponent discards two cards.
// Enchanted creature has lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ASPECT_OF_LAMPREY,
        "Aspect of Lamprey",
        "{3}{B}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(2)),
            },
        )
        .with_text("When this Aura enters, target opponent discards two cards."),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
}
