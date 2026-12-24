use crate::helpers::*;
use crate::ids::GIANT_OPPORTUNITY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Giant Opportunity: You may sacrifice two Foods. If you do, create a 7/7 green Giant creature token. Otherwise, create three Food tokens. (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GIANT_OPPORTUNITY, "Giant Opportunity", "{2}{G}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::SacrificeSeveral {
                filter: ObjectFilter::permanent().subtype("Food").you_control(),
                count: 2,
            },
            then: Some(Box::new(Effect::create_tokens(
                token("eld", token_ids::GIANT_7_7_GREEN),
                1,
            ))),
            otherwise: Some(Box::new(Effect::create_tokens(
                token("eld", token_ids::FOOD),
                3,
            ))),
        },
    )
}
