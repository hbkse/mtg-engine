use crate::helpers::*;
use crate::ids::ARBAAZ_MIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arbaaz Mir: Whenever Arbaaz Mir or another nontoken historic permanent you control enters, Arbaaz Mir deals 1 damage to each opponent and you gain 1 life. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARBAAZ_MIR, "Arbaaz Mir", "{R}{W}", &["Human", "Assassin"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .historic()
                        .token(false)
                        .you_control(),
                ])),
                vec![],
                Effect::seq(vec![damage_each_opponent(1), Effect::gain_life(1)]),
            )
            .with_text("Whenever Arbaaz Mir or another nontoken historic permanent you control enters, Arbaaz Mir deals 1 damage to each opponent and you gain 1 life."),
        )
}
