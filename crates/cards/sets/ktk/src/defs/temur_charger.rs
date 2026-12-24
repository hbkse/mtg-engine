use crate::ids::TEMUR_CHARGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Temur Charger: Morph—Reveal a green card in your hand. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEMUR_CHARGER, "Temur Charger", "{1}{G}", &["Horse"], 3, 1)
        // Rules 702.37a, 701.20a.
        .with_ability(Ability::morph_reveal(ObjectFilter::card_in_hand().color(Color::Green)))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            )
            .with_text("When this creature is turned face up, target creature gains trample until end of turn."),
        )
}
