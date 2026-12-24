use crate::helpers::*;
use crate::ids::HEX_PARASITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hex Parasite: {X}{B/P}: Remove up to X counters from target permanent. For each counter removed this way, this creature gets +1/+0 until end of turn. ({B/P} can be paid with either {B} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEX_PARASITE, "Hex Parasite", "{1}", &["Phyrexian", "Insect"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{X}{B/P}")],
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::seq(vec![
                    // Rules 122.1 / 107.3a: up to the X announced.
                    Effect::RemoveUpToCounters {
                        from: Objects::Target(0),
                        max: Amount::X,
                    }.named("counters"),
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::named("counters"),
                        toughness: Amount::Fixed(0),
                    },
                ]),
            )
            .with_text("{X}{B/P}: Remove up to X counters from target permanent. For each counter removed this way, this creature gets +1/+0 until end of turn."),
        )
}
