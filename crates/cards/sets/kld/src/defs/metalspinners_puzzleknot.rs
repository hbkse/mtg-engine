use crate::helpers::*;
use crate::ids::METALSPINNERS_PUZZLEKNOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Metalspinner's Puzzleknot: When this artifact enters, you draw a card and you lose 1 life.
// {2}{B}, Sacrifice this artifact: You draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(METALSPINNERS_PUZZLEKNOT, "Metalspinner's Puzzleknot", "{2}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(1),
                lose(1, PlayerRef::Controller),
            ]))
            .with_text("When this artifact enters, you draw a card and you lose 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text("{2}{B}, Sacrifice this artifact: You draw a card and you lose 1 life."),
        )
}
