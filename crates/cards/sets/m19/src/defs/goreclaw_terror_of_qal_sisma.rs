use crate::helpers::*;
use crate::ids::GORECLAW_TERROR_OF_QAL_SISMA;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Goreclaw, Terror of Qal Sisma: Creature spells you cast with power 4 or greater cost {2} less to cast.
// Whenever Goreclaw attacks, each creature you control with power 4 or greater gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    // The trample goes first: it doesn't change power, so both
    // instructions affect the same creatures, the ones with power 4 or
    // greater as the ability resolves (rule 611.2c).
    let big = || Objects::Matching(creatures_you_control().min_power(4));
    CardDefinition::creature(
        GORECLAW_TERROR_OF_QAL_SISMA,
        "Goreclaw, Terror of Qal Sisma",
        "{3}{G}",
        &["Bear"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(Creature).min_power(4),
        amount: 2,
        per: None,
    }))
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::gain_keyword(big(), Trample),
            Effect::Pump {
                what: big(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ]))
        .with_text("Whenever Goreclaw attacks, each creature you control with power 4 or greater gets +1/+1 and gains trample until end of turn."),
    )
}
