use crate::helpers::*;
use crate::ids::DREAMWINDER;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dreamwinder: This creature can't attack unless defending player controls an Island.
// {U}, Sacrifice an Island: Target land becomes an Island until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAMWINDER, "Dreamwinder", "{3}{U}", &["Serpent"], 4, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(
                ObjectFilter::permanent().subtype("Island"),
            ),
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{U}"),
                    Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Island")),
                ],
                vec![target_land()],
                Effect::until_end_of_turn(Objects::Target(0), land_of_type("Island")),
            )
            .with_text(
                "{U}, Sacrifice an Island: Target land becomes an Island until end of turn.",
            ),
        )
}
