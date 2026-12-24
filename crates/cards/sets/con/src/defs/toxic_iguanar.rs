use crate::helpers::*;
use crate::ids::TOXIC_IGUANAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Toxic Iguanar: This creature has deathtouch as long as you control a green permanent. (Any amount of damage a creature with deathtouch deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOXIC_IGUANAR, "Toxic Iguanar", "{R}", &["Lizard"], 1, 1).with_ability(
        Ability::as_long_as(
            you_control_one(ObjectFilter::permanent().color(Color::Green)),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
            },
        ),
    )
}
