use crate::helpers::*;
use crate::ids::PARASITIC_STRIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Parasitic Strix: Flying
// When this creature enters, if you control a black permanent, target player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARASITIC_STRIX, "Parasitic Strix", "{2}{U}", &["Bird"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                you_control_one(ObjectFilter::permanent().color(Color::Black)),
                vec![TargetSpec::player()],
                Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
            )
            .with_text("When this creature enters, if you control a black permanent, target player loses 2 life and you gain 2 life."),
        )
}
