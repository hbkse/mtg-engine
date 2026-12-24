use crate::helpers::count;
use crate::ids::ROAD_RUIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Road // Ruin
// Road ({2}{G}, Instant): Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Ruin ({1}{R}{R}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Ruin deals damage to target creature equal to the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::split_card(
        ROAD_RUIN,
        CardDefinition::instant(ROAD_RUIN, "Road", "{2}{G}").spell(
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::BattlefieldTapped,
            ),
        ),
        CardDefinition::sorcery(ROAD_RUIN, "Ruin", "{1}{R}{R}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                },
            ),
    )
}
