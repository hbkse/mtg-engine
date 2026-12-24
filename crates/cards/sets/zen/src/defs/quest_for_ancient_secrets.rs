use crate::helpers::*;
use crate::ids::QUEST_FOR_ANCIENT_SECRETS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quest for Ancient Secrets: Whenever a card is put into your graveyard from anywhere, you may put a quest counter on this enchantment.
// Remove five quest counters from this enchantment and sacrifice it: Target player shuffles their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUEST_FOR_ANCIENT_SECRETS, "Quest for Ancient Secrets", "{U}")
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::in_zone(FilterZone::Any).represented_by_card().you_own(),
                    FilterZone::Any,
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("Whenever a card is put into your graveyard from anywhere, you may put a quest counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::RemoveCounters {
                        counter: named("quest"),
                        count: 5,
                    },
                    Cost::SacrificeThis,
                ],
                vec![TargetSpec::player()],
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
                    ),
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("Remove five quest counters from this enchantment and sacrifice it: Target player shuffles their graveyard into their library."),
        )
}
