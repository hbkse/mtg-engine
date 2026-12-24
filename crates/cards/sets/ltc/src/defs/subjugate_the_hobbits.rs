use crate::helpers::*;
use crate::ids::SUBJUGATE_THE_HOBBITS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Subjugate the Hobbits: Gain control of each noncommander creature with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUBJUGATE_THE_HOBBITS, "Subjugate the Hobbits", "{5}{U}{U}").spell(
        vec![],
        Effect::GainControl {
            what: Objects::Matching(
                ObjectFilter::creature()
                    .with(!Predicate::Commander)
                    .max_mana_value(3),
            ),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}
