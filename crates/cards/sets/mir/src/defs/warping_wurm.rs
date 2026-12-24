use crate::helpers::*;
use crate::ids::WARPING_WURM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Warping Wurm: Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
// At the beginning of your upkeep, this creature phases out unless you pay {2}{G}{U}.
// Whenever this creature phases in, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARPING_WURM, "Warping Wurm", "{2}{G}{U}", &["Wurm"], 1, 1)
        .with_keywords(&[Keyword::Phasing])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}{G}{U}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::phase_out(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, this creature phases out unless you pay {2}{G}{U}."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::phases_in(ObjectFilter::attached_self()),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever this creature phases in, put a +1/+1 counter on it."),
        )
}
