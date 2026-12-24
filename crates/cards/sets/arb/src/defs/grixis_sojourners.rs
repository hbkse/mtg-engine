use crate::ids::GRIXIS_SOJOURNERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grixis Sojourners: When you cycle this card and when this creature dies, you may exile target card from a graveyard.
// Cycling {2}{B} ({2}{B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIXIS_SOJOURNERS, "Grixis Sojourners", "{1}{U}{B}{R}", &["Zombie", "Ogre"], 4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::CycleThis,
                    Trigger::dies(ObjectFilter::attached_self()),
                ]),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::Optional {
                    effect: Box::new(Effect::exile(Objects::Target(0))),
                },
            )
            .with_text("When you cycle this card and when this creature dies, you may exile target card from a graveyard."),
        )
        .with_ability(Ability::cycling("{2}{B}"))
}
