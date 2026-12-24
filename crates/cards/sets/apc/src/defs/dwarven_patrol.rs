use crate::ids::DWARVEN_PATROL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Dwarven Patrol: This creature doesn't untap during your untap step.
// Whenever you cast a nonred spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_PATROL, "Dwarven Patrol", "{2}{R}", &["Dwarf"], 4, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().not_color(Color::Red)),
                vec![],
                Effect::Untap(Objects::This),
            )
            .with_text("Whenever you cast a nonred spell, untap this creature."),
        )
}
