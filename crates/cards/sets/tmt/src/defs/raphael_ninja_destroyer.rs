use crate::ids::RAPHAEL_NINJA_DESTROYER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Raphael, Ninja Destroyer: Raphael must be blocked if able.
// Enrage — Whenever Raphael is dealt damage, add that much {R}. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPHAEL_NINJA_DESTROYER,
        "Raphael, Ninja Destroyer",
        "{2}{R}{R}",
        &["Mutant", "Ninja", "Turtle"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            // Rule 106.4: mana that persists until end of turn.
            Effect::ProduceMana {
                mana: ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Red],
                    count: Amount::EventAmount,
                },
                restriction: None,
                rider: None,
                persistent: true,
            },
        )
        .with_text("Enrage — Whenever Raphael is dealt damage, add that much {R}. Until end of turn, you don't lose this mana as steps and phases end."),
    )
}
