use crate::ids::DEVOURING_RAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Devouring Rage: As an additional cost to cast this spell, you may sacrifice any number of Spirits.
// Target creature gets +3/+0 until end of turn. For each Spirit sacrificed this way, that creature gets an additional +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEVOURING_RAGE, "Devouring Rage", "{4}{R}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
            ObjectFilter::permanent().subtype("Spirit").you_control(),
            0,
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Plus(
                    Box::new(Amount::Scaled(
                        Box::new(Amount::Aggregate {
                            over: Objects::PaidForCost,
                            what: Aggregate::Count,
                        }),
                        3,
                    )),
                    3,
                ),
                toughness: Amount::Fixed(0),
            },
        )
}
