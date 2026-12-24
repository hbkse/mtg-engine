use crate::helpers::*;
use crate::ids::THE_FIRST_IROAN_GAMES;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// The First Iroan Games: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Create a 1/1 white Human Soldier creature token.
// II — Put three +1/+1 counters on target creature you control.
// III — If you control a creature with power 4 or greater, draw two cards.
// IV — Create a Gold token. (It's an artifact with "Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_FIRST_IROAN_GAMES, "The First Iroan Games", "{2}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("thb", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
            )
            .with_text("I — Create a 1/1 white Human Soldier creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::creature().you_control()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 3),
            )
            .with_text("II — Put three +1/+1 counters on target creature you control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::when(ferocious(), Effect::draw(2)),
            )
            .with_text("III — If you control a creature with power 4 or greater, draw two cards."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::create_tokens(token("thb", token_ids::GOLD), 1),
            )
            .with_text("IV — Create a Gold token. (It's an artifact with \"Sacrifice this token: Add one mana of any color.\")"),
        )
}
