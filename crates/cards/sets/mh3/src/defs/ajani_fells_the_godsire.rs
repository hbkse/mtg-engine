use crate::helpers::*;
use crate::ids::AJANI_FELLS_THE_GODSIRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ajani Fells the Godsire: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Exile target creature an opponent controls with power 3 or greater.
// II — Create a 2/1 white Cat Warrior creature token, then put a vigilance counter on a creature you control.
// III — Target creature you control gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(AJANI_FELLS_THE_GODSIRE, "Ajani Fells the Godsire", "{3}{W}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(
                    ObjectFilter::creature().opponent_controls().min_power(3),
                )],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("I — Exile target creature an opponent controls with power 3 or greater."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("mh3", token_ids::CAT_WARRIOR_2_1_WHITE), 1),
                    // Not a target: chosen as the chapter resolves, the
                    // token included (rule 608.2d).
                    Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                        .named("chosen"),
                    put_counters(Objects::named("chosen"), named("vigilance"), 1),
                ]),
            )
            .with_text("II — Create a 2/1 white Cat Warrior creature token, then put a vigilance counter on a creature you control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(creatures_you_control())],
                Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
            )
            .with_text("III — Target creature you control gains double strike until end of turn."),
        )
}
