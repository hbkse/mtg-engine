use crate::helpers::*;
use crate::ids::KYKAR_ZEPHYR_AWAKENER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kykar, Zephyr Awakener: Flying. Whenever you cast a noncreature spell, choose one — Exile another target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step; or create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYKAR_ZEPHYR_AWAKENER,
        "Kykar, Zephyr Awakener",
        "{2}{W}{U}",
        &["Bird", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered_modal(
        Trigger::you_cast(ObjectFilter::spell().not_type(Creature)),
        None,
        vec![
            (
                vec![TargetSpec::creature().you_control().other()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                ]),
            ),
            (
                vec![],
                Effect::create_tokens(
                    token("fdn", token_ids::SPIRIT_1_1_WHITE_FLYING),
                    1,
                ),
            ),
        ],
        false,
    ).with_text("Whenever you cast a noncreature spell, choose one —\n• Exile another target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step.\n• Create a 1/1 white Spirit creature token with flying."))
}
