use crate::helpers::creatures_you_control;
use crate::ids::ESSENCE_OF_ANTIQUITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Essence of Antiquity: Disguise {2}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, creatures you control gain hexproof until end of turn. Untap them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ESSENCE_OF_ANTIQUITY, "Essence of Antiquity", "{3}{W}{W}", &["Golem"], 1, 10)
        .also_type(CardType::Artifact)
        .with_ability(Ability::disguise("{2}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Hexproof),
                    Effect::Untap(Objects::Matching(creatures_you_control())),
                ]),
            )
            .with_text("When this creature is turned face up, creatures you control gain hexproof until end of turn. Untap them."),
        )
}
