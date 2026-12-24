use crate::helpers::*;
use crate::ids::EXPLORATION_BROODSHIP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Exploration Broodship: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 3+ | You may play an additional land on each of your turns.
// 8+ | Flying
// Once during each of your turns, you may cast a permanent spell from your graveyard by sacrificing a land in addition to paying its other costs.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXPLORATION_BROODSHIP, "Exploration Broodship", "{G}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 4)
        .with_ability(Ability::station())
        .station_symbol(
            3,
            vec![Ability::Static(StaticAbility::AdditionalLand)],
            false,
        )
        .station_symbol(
            8,
            vec![
                Ability::Keyword(Keyword::Flying),
                // Rule 601.3: once during each of your turns.
                Ability::Static(StaticAbility::MayPlay {
                    exiled_instead_of_graveyard: false,
                    filter: permanent_card(FilterZone::Graveyard).you_own(),
                    cast_only: true,
                    free: false,
                    once_per_type: false,
                    condition: Some(Condition::All(vec![
                        Condition::YourTurn,
                        Condition::PermissionUnusedThisTurn,
                    ])),
                    additional_costs: vec![Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    )],
                    life_for_mana_value: false,
                }),
            ],
            true,
        )
}
