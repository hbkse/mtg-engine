use crate::helpers::*;
use crate::ids::MANNICHI_THE_FEVERED_DREAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Mannichi, the Fevered Dream: {1}{R}: Switch each creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANNICHI_THE_FEVERED_DREAM,
        "Mannichi, the Fevered Dream",
        "{2}{R}",
        &["Spirit"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature()),
                ContinuousEffectKind::SwitchPowerToughness,
            ),
        )
        .with_text("{1}{R}: Switch each creature's power and toughness until end of turn."),
    )
}
