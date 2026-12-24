use crate::helpers::*;
use crate::ids::INVASION_OF_VRYN_OVERLOADED_MAGE_RING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion of Vryn: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, draw three cards, then discard a card.
// // Overloaded Mage-Ring: {1}, {T}, Sacrifice this artifact: Copy target spell you control. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_VRYN_OVERLOADED_MAGE_RING,
        "Invasion of Vryn",
        "{3}{U}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![Effect::draw(3), discard(1)]))
            .with_text("When this Siege enters, draw three cards, then discard a card."),
    )
    .with_back_face(
        CardDefinition::artifact(
            INVASION_OF_VRYN_OVERLOADED_MAGE_RING,
            "Overloaded Mage-Ring",
            "",
        )
        .with_color_indicator(&[Color::Blue])
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::spell().you_control())],
                Effect::copy_spell(0).times(mtg_engine_core::effect::Amount::Fixed(1)),
            )
            .with_text("{1}, {T}, Sacrifice this artifact: Copy target spell you control. You may choose new targets for the copy."),
        ),
    )
}
