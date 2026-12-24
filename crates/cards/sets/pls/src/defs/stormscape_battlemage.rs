use crate::ids::STORMSCAPE_BATTLEMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stormscape Battlemage: Kicker {W} and/or {2}{B} (You may pay an additional {W} and/or {2}{B} as you cast this spell.)
// When this creature enters, if it was kicked with its {W} kicker, you gain 3 life.
// When this creature enters, if it was kicked with its {2}{B} kicker, destroy target nonblack creature. That creature can't be regenerated.
// Rule 702.33f: each "kicked with its [A] kicker" ability is linked
// to that kicker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMSCAPE_BATTLEMAGE,
        "Stormscape Battlemage",
        "{2}{U}",
        &["Metathran", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{W}"))
    .with_ability(Ability::kicker("{2}{B}"))
    .with_ability(
        Ability::triggered_if(
            mtg_engine_core::ability::Trigger::this_enters(),
            mtg_engine_core::effect::Condition::KickedWith(0),
            vec![],
            mtg_engine_core::effect::Effect::gain_life(3),
        )
        .with_text("When this creature enters, if it was kicked with its {W} kicker, you gain 3 life."),
    )
    .with_ability(
        Ability::triggered_if(
            mtg_engine_core::ability::Trigger::this_enters(),
            mtg_engine_core::effect::Condition::KickedWith(1),
            vec![mtg_engine_core::target::TargetSpec::object(
                ObjectFilter::creature().not_color(mtg_engine_core::mana::Color::Black),
            )],
            mtg_engine_core::effect::Effect::destroy_no_regeneration(mtg_engine_core::effect::Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked with its {2}{B} kicker, destroy target nonblack creature. That creature can't be regenerated."),
    )
}
