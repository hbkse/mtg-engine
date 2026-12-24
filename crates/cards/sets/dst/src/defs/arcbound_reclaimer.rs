use crate::ids::ARCBOUND_RECLAIMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Arcbound Reclaimer: Remove a +1/+1 counter from this creature: Put target artifact card from your graveyard on top of your library.
// Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_RECLAIMER, "Arcbound Reclaimer", "{4}", &["Golem"], 0, 0)
.also_type(CardType::Artifact)
.modular(2)
.with_ability(Ability::activated(vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 1,
            }], vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Artifact),
                )], Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                }).with_text("Remove a +1/+1 counter from this creature: Put target artifact card from your graveyard on top of your library."))
}
