use crate::ids::ZENOS_YAE_GALVUS_SHINRYU_TRANSCENDENT_RIVAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Zenos yae Galvus: My First Friend — When Zenos yae Galvus enters, choose a creature an opponent controls. Until end of turn, creatures other than Zenos yae Galvus and the chosen creature get -2/-2.
// When the chosen creature leaves the battlefield, transform Zenos yae Galvus.
// // Shinryu, Transcendent Rival: Flying
// As this creature transforms into Shinryu, choose an opponent.
// Burning Chains — When the chosen player loses the game, you win the game.
pub fn card() -> CardDefinition {
    // Shinryu's other two abilities do nothing in a two-player game (the
    // only engine this is): the chosen opponent is the only one, and their
    // loss already wins you the game (104.2a). They aren't written.
    let back = CardDefinition::creature(
        ZENOS_YAE_GALVUS_SHINRYU_TRANSCENDENT_RIVAL,
        "Shinryu, Transcendent Rival",
        "",
        &["Dragon"],
        8,
        8,
    )
    .legendary()
    .with_color_indicator(&[Color::Black])
    .with_keywords(&[Keyword::Flying]);
    CardDefinition::creature(
        ZENOS_YAE_GALVUS_SHINRYU_TRANSCENDENT_RIVAL,
        "Zenos yae Galvus",
        "{3}{B}{B}",
        &["Human", "Noble", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        // Rule 607.2: the enters ability remembers the chosen creature for
        // the leaves-the-battlefield ability; not targeted.
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::creature().opponent_controls(),
                1,
            ).named("chosen"),
            Effect::Remember(Objects::named("chosen")),
            // Rule 611.2c: the creatures there now.
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::creature()
                        .other()
                        .except(ObjectFilter::permanent().remembered_by_source()),
                ),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ]))
        .with_text("My First Friend — When Zenos yae Galvus enters, choose a creature an opponent controls. Until end of turn, creatures other than Zenos yae Galvus and the chosen creature get -2/-2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::permanent().remembered_by_source()),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When the chosen creature leaves the battlefield, transform Zenos yae Galvus."),
    )
    .with_back_face(back)
}
