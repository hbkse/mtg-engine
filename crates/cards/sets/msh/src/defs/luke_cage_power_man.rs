use crate::ids::LUKE_CAGE_POWER_MAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Luke Cage, Power Man: Unbreakable Skin — Whenever Luke Cage attacks alone, he gets +2/+0 and gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy him.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUKE_CAGE_POWER_MAN,
        "Luke Cage, Power Man",
        "{3}{W}",
        &["Human", "Hero"],
        2,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            ]),
        )
        .with_text("Unbreakable Skin — Whenever Luke Cage attacks alone, he gets +2/+0 and gains indestructible until end of turn."),
    )
}
