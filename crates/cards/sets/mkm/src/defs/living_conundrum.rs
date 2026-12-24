use crate::helpers::count;
use crate::ids::LIVING_CONUNDRUM;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Living Conundrum: Hexproof
// If you would draw a card while your library has no cards in it, skip that draw instead.
// As long as there are no cards in your library, this creature has base power and toughness 10/10 and has flying and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_CONUNDRUM,
        "Living Conundrum",
        "{4}{U}",
        &["Elemental"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Hexproof])
    // Rules 614.10, 121.6: skipping the draw is doing nothing instead.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: Some(Condition::AmountEquals {
                amount: count(ObjectFilter::card_in_library().you_control()),
                n: 0,
            }),
            already_drawn: 0,
        },
        instead: Instead::Effect(Box::new(Effect::seq(vec![]))),
    }))
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::AmountEquals {
            amount: count(ObjectFilter::card_in_library().you_control()),
            n: 0,
        },
        ability: Box::new(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_base_pt: Some((10, 10)),
                add_abilities: vec![
                    Ability::Keyword(Keyword::Flying),
                    Ability::Keyword(Keyword::Vigilance),
                ],
                ..Default::default()
            },
        }),
    }))
}
