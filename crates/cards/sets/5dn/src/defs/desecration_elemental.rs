use crate::ids::DESECRATION_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Desecration Elemental: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Whenever a player casts a spell, sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESECRATION_ELEMENTAL,
        "Desecration Elemental",
        "{3}{B}",
        &["Elemental"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a player casts a spell, sacrifice a creature."),
    )
}
