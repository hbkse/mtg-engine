use crate::helpers::*;
use crate::ids::OHRAN_YETI;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ohran Yeti: {2}{S}: Target snow creature gains first strike until end of turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OHRAN_YETI, "Ohran Yeti", "{3}{R}", &["Yeti"], 3, 3)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{S}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Snow),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            )
            .with_text("{2}{S}: Target snow creature gains first strike until end of turn."),
        )
}
