use crate::helpers::*;
use crate::ids::STARSHIP_ENTERPRISE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Starship Enterprise: Landfall — Whenever a land you control enters, put four charge counters on Starship Enterprise.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 16+.)
// 16+ | Flying
// Whenever Starship Enterprise deals combat damage to a player, draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STARSHIP_ENTERPRISE, "Starship Enterprise", "{5}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 6)

        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                put_counters(Objects::This, named("charge"), 4),
            )
            .with_text("Landfall — Whenever a land you control enters, put four charge counters on Starship Enterprise."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            16,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    },
                )
                .with_text("Whenever Starship Enterprise deals combat damage to a player, draw that many cards."),
            ],
            true,
        )
}
