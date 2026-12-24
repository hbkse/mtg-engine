use crate::helpers::*;
use crate::ids::BATTLE_FOR_BRETAGARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// Battle for Bretagard: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 1/1 white Human Warrior creature token.
// II — Create a 1/1 green Elf Warrior creature token.
// III — Choose any number of artifact tokens and/or creature tokens you control with different names. For each of them, create a token that's a copy of it.
pub fn card() -> CardDefinition {
    CardDefinition::saga(BATTLE_FOR_BRETAGARD, "Battle for Bretagard", "{1}{G}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("khm", token_ids::HUMAN_WARRIOR_1_1_WHITE), 1),
            )
            .with_text("I — Create a 1/1 white Human Warrior creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::create_tokens(token("khm", token_ids::ELF_WARRIOR_1_1_GREEN), 1),
            )
            .with_text("II — Create a 1/1 green Elf Warrior creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        add_to_chosen: false,
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent()
                            .token(true)
                            .any_type(&[CardType::Artifact, CardType::Creature])
                            .you_control(),
                        count: Amount::Fixed(i32::MAX),
                        per_type: false,
                        up_to: true,
                        together: vec![Together::DifferentNames],
                    }.named("chosen"),
                    token_copy(Objects::named("chosen"), CopyExceptions::default()),
                ]),
            )
            .with_text("III — Choose any number of artifact tokens and/or creature tokens you control with different names. For each of them, create a token that's a copy of it."),
        )
}
