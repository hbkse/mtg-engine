use crate::helpers::*;
use crate::ids::ARTISTIC_PROCESS;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Artistic Process: Choose one —
// • Artistic Process deals 6 damage to target creature.
// • Artistic Process deals 2 damage to each creature you don't control.
// • Create a 3/3 blue and red Elemental creature token with flying. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARTISTIC_PROCESS, "Artistic Process", "{3}{R}{R}").modal(vec![
        (vec![TargetSpec::creature()], Effect::damage(6, 0)),
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature().with(!Predicate::Controller(ControllerFilter::You)),
                ),
                amount: Amount::Fixed(2),
            },
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("sos", token_ids::ELEMENTAL_3_3_BLUE_RED), 1)
                    .named("created"),
                Effect::gain_keyword(Objects::named("created"), Haste),
            ]),
        ),
    ])
}
