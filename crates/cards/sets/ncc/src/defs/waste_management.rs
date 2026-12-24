use crate::helpers::*;
use crate::ids::WASTE_MANAGEMENT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Waste Management: Kicker {3}{B} (You may pay an additional {3}{B} as you cast this spell.)
// Exile up to two target cards from a single graveyard. If this spell was kicked, instead exile target player's graveyard. Create a 2/2 black Rogue creature token for each creature card exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WASTE_MANAGEMENT, "Waste Management", "{2}{B}")
        .with_ability(Ability::kicker("{3}{B}"))
        .spell(
            // Rule 601.2c: kicked, it targets a player instead of cards.
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .optional()
                    .unless_kicked(),
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .optional()
                    .same_zone_as(0)
                    .unless_kicked(),
                TargetSpec::player().if_kicked(),
            ],
            Effect::seq(vec![
                Effect::if_else(
                    Condition::Kicked,
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().controlled_by_target(0),
                    )),
                    Effect::exile(Objects::EachTarget),
                )
                .named("exiled"),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("ncc", token_ids::ROGUE),
                    count(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature)
                            .among(Objects::named("exiled")),
                    ),
                ),
            ]),
        )
}
