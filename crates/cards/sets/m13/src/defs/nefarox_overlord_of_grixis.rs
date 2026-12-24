use crate::ids::NEFAROX_OVERLORD_OF_GRIXIS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nefarox, Overlord of Grixis: Flying
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// Whenever Nefarox attacks alone, defending player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEFAROX_OVERLORD_OF_GRIXIS,
        "Nefarox, Overlord of Grixis",
        "{4}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::exalted())
    .with_ability(
        // Rule 506.5: attacking alone.
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::attached_self()),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::DefendingPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever Nefarox attacks alone, defending player sacrifices a creature of their choice."),
    )
}
