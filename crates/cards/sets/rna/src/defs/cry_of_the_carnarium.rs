use crate::ids::CRY_OF_THE_CARNARIUM;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Cry of the Carnarium: All creatures get -2/-2 until end of turn. Exile all creature cards in all graveyards that were put there from the battlefield this turn. If a creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRY_OF_THE_CARNARIUM, "Cry of the Carnarium", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .events_this_turn(
                        EventFilter::dies(ObjectFilter::creature()),
                        EventRole::Object,
                    ),
            )),
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard {
                    what: ObjectFilter::creature(),
                },
                instead: Instead::ExileWithSource(None),
            })]),
        ]),
    )
}
