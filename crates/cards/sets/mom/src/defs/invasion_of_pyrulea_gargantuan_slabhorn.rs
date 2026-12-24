use crate::ids::INVASION_OF_PYRULEA_GARGANTUAN_SLABHORN;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Invasion of Pyrulea: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, scry 3, then reveal the top card of your library. If it's a land or double-faced card, draw a card.
// // Gargantuan Slabhorn: Trample, ward {2}
// Other transformed permanents you control have trample and ward {2}.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    let transformed = || {
        ObjectFilter::permanent()
            .transformed()
            .you_control()
            .other()
    };
    CardDefinition::battle(
        INVASION_OF_PYRULEA_GARGANTUAN_SLABHORN,
        "Invasion of Pyrulea",
        "{G}{U}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::scry(3),
            Effect::Reveal(top()),
            Effect::when(
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library().any_of(vec![
                        ObjectFilter::card_in_library().with_type(CardType::Land),
                        ObjectFilter::card_in_library().double_faced(),
                    ]),
                },
                Effect::draw(1),
            ),
        ]))
        .with_text("When this Siege enters, scry 3, then reveal the top card of your library. If it's a land or double-faced card, draw a card."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_PYRULEA_GARGANTUAN_SLABHORN,
            "Gargantuan Slabhorn",
            "",
            &["Beast"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Green, Color::Blue])
        .with_keywords(&[Trample])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(Ability::grant(transformed(), Trample))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: transformed(),
            ability: Box::new(Ability::ward("{2}", 0)),
        })),
    )
}
