use crate::helpers::*;
use crate::ids::LIGHTMINE_FIELD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Lightmine Field: Whenever one or more creatures attack, this enchantment deals damage to each of those creatures equal to the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIGHTMINE_FIELD, "Lightmine Field", "{2}{W}{W}").with_ability(
        // Rule 603.2c: "those creatures" are the ones that attacked
        // (`Objects::named("them")` of a "one or more" trigger); the amount is
        // the number of attackers as it resolves (ruling).
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::new(EventKind::Attacked).object(ObjectFilter::creature())),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().among(Objects::named("them"))),
                amount: count(ObjectFilter::creature().attacking()),
            },
        )
        .with_text("Whenever one or more creatures attack, this enchantment deals damage to each of those creatures equal to the number of attacking creatures."),
    )
}
