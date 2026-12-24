use crate::helpers::*;
use crate::ids::WIZARD_CLASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wizard Class: (Gain the next level as a sorcery to add its ability.)
// You have no maximum hand size.
// {2}{U}: Level 2
// When this Class becomes level 2, draw two cards.
// {4}{U}: Level 3
// Whenever you draw a card, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::class(WIZARD_CLASS, "Wizard Class", "{U}")
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
        .class_level(
            2,
            "{2}{U}",
            vec![
                Ability::triggered(
                    Trigger::this_class_becomes_level(2),
                    vec![],
                    Effect::draw(2),
                )
                .with_text("When this Class becomes level 2, draw two cards."),
            ],
        )
        .class_level(
            3,
            "{4}{U}",
            vec![
                Ability::triggered(
                    Trigger::draws(Who::You, None),
                    vec![TargetSpec::object(creatures_you_control())],
                    plus_one_counter_on(Objects::Target(0)),
                )
                .with_text(
                    "Whenever you draw a card, put a +1/+1 counter on target creature you control.",
                ),
            ],
        )
}
