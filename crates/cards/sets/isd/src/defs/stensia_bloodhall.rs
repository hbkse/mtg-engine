use crate::helpers::*;
use crate::ids::STENSIA_BLOODHALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Stensia Bloodhall: {T}: Add {C}.
// {3}{B}{R}, {T}: This land deals 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::land(STENSIA_BLOODHALL, "Stensia Bloodhall")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}{R}"), Cost::Tap],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(2, 0),
            )
            .with_text(
                "{3}{B}{R}, {T}: This land deals 2 damage to target player or planeswalker.",
            ),
        )
}
