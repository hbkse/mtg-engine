use crate::helpers::*;
use crate::ids::STONE_OF_ERECH;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Stone of Erech: If a creature an opponent controls would die, exile it instead.
// {2}, {T}, Sacrifice Stone of Erech: Exile target player's graveyard. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STONE_OF_ERECH, "Stone of Erech", "{1}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: opponents_creature(),
            },
            instead: Instead::Exile,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    )),
                    Effect::draw(1),
                ]),
            )
            .with_text(
                "{2}, {T}, Sacrifice Stone of Erech: Exile target player's graveyard. Draw a card.",
            ),
        )
}
