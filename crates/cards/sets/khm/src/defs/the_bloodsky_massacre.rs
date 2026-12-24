use crate::helpers::*;
use crate::ids::THE_BLOODSKY_MASSACRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// The Bloodsky Massacre: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 2/3 red Demon Berserker creature token with menace.
// II — Whenever a Berserker attacks this turn, you draw a card and you lose 1 life.
// III — Add {R} for each Berserker you control. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_BLOODSKY_MASSACRE, "The Bloodsky Massacre", "{1}{B}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("khm", token_ids::DEMON_BERSERKER), 1),
            )
            .with_text("I — Create a 2/3 red Demon Berserker creature token with menace."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(
                        ObjectFilter::creature().subtype("Berserker"),
                    ))),
                    Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
                ),
            )
            .with_text("II — Whenever a Berserker attacks this turn, you draw a card and you lose 1 life."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Per {
                        mana: ManaType::Red,
                        filter: ObjectFilter::permanent().you_control().subtype("Berserker"),
                    },
                    restriction: None,
                    rider: None,
                    persistent: true,
                },
            )
            .with_text("III — Add {R} for each Berserker you control. Until end of turn, you don't lose this mana as steps and phases end."),
        )
}
