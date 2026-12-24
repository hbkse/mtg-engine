use crate::ids::GIGANTIFORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gigantiform: Kicker {4}
// Enchant creature
// Enchanted creature has base power and toughness 8/8 and has trample.
// When this Aura enters, if it was kicked, you may search your library for a card named Gigantiform, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GIGANTIFORM, "Gigantiform", "{3}{G}{G}", ObjectFilter::creature())
        .with_ability(Ability::kicker("{4}"))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_base_pt: Some((8, 8)),
                add_abilities: vec![Ability::Keyword(Keyword::Trample)],
                ..Default::default()
            },
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Kicked,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::card_in_library().named("Gigantiform"),
                        1,
                        CardDestination::Battlefield,
                    )),
                },
            )
            .with_text("When this Aura enters, if it was kicked, you may search your library for a card named Gigantiform, put it onto the battlefield, then shuffle."),
        )
}
