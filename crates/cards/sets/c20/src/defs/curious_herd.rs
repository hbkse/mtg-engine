use crate::helpers::*;
use crate::ids::CURIOUS_HERD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Curious Herd: Choose target opponent. You create X 3/3 green Beast creature tokens, where X is the number of artifacts that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CURIOUS_HERD, "Curious Herd", "{3}{G}").spell(
        vec![TargetSpec::opponent()],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("c20", token_ids::BEAST_3_3_GREEN),
            count(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .controlled_by_target(0),
            ),
        ),
    )
}
