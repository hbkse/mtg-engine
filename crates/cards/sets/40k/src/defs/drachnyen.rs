use crate::ids::DRACHNYEN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drach'Nyen: Echo of the First Murder — When Drach'Nyen enters, exile up to one target creature.
// Daemon Sword — Equipped creature has menace and gets +X/+0, where X is the exiled card's power.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DRACHNYEN, "Drach'Nyen", "{4}{B}{R}", "{2}")
        .legendary()
        // Rule 607.2a: "the exiled card" is what the linked ability exiled.
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().optional()],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("Echo of the First Murder — When Drach'Nyen enters, exile up to one target creature."),
        )
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            // Several exiled cards (the trigger copied): their total power.
            power: Amount::at_least_zero(Amount::Aggregate { over: Objects::ExiledWithThis, what: Aggregate::TotalPower }),
            toughness: Amount::Fixed(0),
        }))
}
