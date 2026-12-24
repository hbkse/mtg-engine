use crate::ids::MERROW_LEVITATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Merrow Levitator: {T}: Target creature gains flying until end of turn.
// Whenever you cast a blue spell, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERROW_LEVITATOR,
        "Merrow Levitator",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{T}: Target creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Blue)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you cast a blue spell, you may untap this creature."),
    )
}
