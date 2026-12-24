use crate::helpers::*;
use crate::ids::KITSUNE_MYSTIC_AUTUMN_TAIL_KITSUNE_SAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Kitsune Mystic: At the beginning of the end step, if this creature is enchanted by two or more Auras, flip it.
// // Autumn-Tail, Kitsune Sage: {1}: Attach target Aura attached to a creature to another creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KITSUNE_MYSTIC_AUTUMN_TAIL_KITSUNE_SAGE, "Kitsune Mystic", "{3}{W}", &["Fox", "Wizard"], 2, 3)
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::permanent().subtype("Aura").attached_to(ObjectFilter::attached_self())),
                n: 2,
            },
            vec![],
            Effect::Flip(Objects::This),
        )
        .with_text("At the beginning of the end step, if this creature is enchanted by two or more Auras, flip it."),
    )
    .flips_into(
        CardDefinition::creature(KITSUNE_MYSTIC_AUTUMN_TAIL_KITSUNE_SAGE, "Autumn-Tail, Kitsune Sage", "", &["Fox", "Wizard"], 4, 5)
            .legendary()
            .with_ability(
                Ability::activated(
                    vec![mana("{1}")],
                    vec![TargetSpec::object(ObjectFilter::permanent().subtype("Aura").attached_to(ObjectFilter::creature()))],
                    Effect::seq(vec![
                        // Rules 701.3a-b: "another creature" isn't targeted;
                        // it's chosen as the ability resolves.
                        Effect::choose_objects(PlayerRef::Controller, ObjectFilter::creature().attachable_by(0), 1).named("chosen"),
                        Effect::Attach { what: Objects::Target(0), to: Objects::named("chosen") },
                    ]),
                )
                .with_text("{1}: Attach target Aura attached to a creature to another creature."),
            ),
    )
}
