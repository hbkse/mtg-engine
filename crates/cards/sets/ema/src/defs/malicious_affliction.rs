use crate::ids::MALICIOUS_AFFLICTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Malicious Affliction: Morbid — When you cast this spell, if a creature died this turn, you may copy Malicious Affliction and may choose a new target for the copy.
// Destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MALICIOUS_AFFLICTION, "Malicious Affliction", "{B}{B}")
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast_this_spell(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::copy_spell(Objects::Triggering)),
            },
        )
        .with_text("Morbid — When you cast this spell, if a creature died this turn, you may copy Malicious Affliction and may choose a new target for the copy."),
    )
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
