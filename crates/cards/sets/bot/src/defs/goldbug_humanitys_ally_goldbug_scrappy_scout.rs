use crate::helpers::*;
use crate::ids::GOLDBUG_HUMANITYS_ALLY_GOLDBUG_SCRAPPY_SCOUT;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Goldbug, Humanity's Ally: More Than Meets the Eye {W}{U} (You may cast this card converted for {W}{U}.)
// Prevent all combat damage that would be dealt to attacking Humans you control.
// Whenever you cast your second spell each turn, convert Goldbug.
// Goldbug, Scrappy Scout: Living metal (During your turn, this Vehicle is also a creature.)
// Human spells you control can't be countered.
// Whenever Goldbug and at least one Human attack, draw a card and convert Goldbug.
pub fn card() -> CardDefinition {
    let human = || ObjectFilter::permanent().subtype("Human");
    CardDefinition::creature(
        GOLDBUG_HUMANITYS_ALLY_GOLDBUG_SCRAPPY_SCOUT,
        "Goldbug, Humanity's Ally",
        "{1}{W}{U}",
        &["Robot"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{W}{U}"))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: Some(human().attacking().you_control()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::Convert(Objects::This),
        )
        .with_text("Whenever you cast your second spell each turn, convert Goldbug."),
    )
    .with_back_face(
        CardDefinition::artifact(
            GOLDBUG_HUMANITYS_ALLY_GOLDBUG_SCRAPPY_SCOUT,
            "Goldbug, Scrappy Scout",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(1, 3)
        .with_color_indicator(&[Color::White, Color::Blue])
        .with_ability(Ability::living_metal())
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().subtype("Human").you_control(),
        )))
        .with_ability(
            // Rule 603.2: the other attacker is checked as Goldbug attacks.
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::this_attacks()),
                    condition: control_at_least(human().attacking(), 1),
                },
                vec![],
                Effect::seq(vec![Effect::draw(1), Effect::Convert(Objects::This)]),
            )
            .with_text(
                "Whenever Goldbug and at least one Human attack, draw a card and convert Goldbug.",
            ),
        ),
    )
}
