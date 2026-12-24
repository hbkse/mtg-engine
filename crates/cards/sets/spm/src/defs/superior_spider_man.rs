use crate::ids::SUPERIOR_SPIDER_MAN;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Superior Spider-Man: Mind Swap — You may have Superior Spider-Man enter as a copy of any creature card in a graveyard, except his name is Superior Spider-Man and he's a 4/4 Spider Human Hero in addition to his other types. When you do, exile that card.
// (Mind Swap is an ability word, rule 207.2c: no rules meaning.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUPERIOR_SPIDER_MAN,
        "Superior Spider-Man",
        "{2}{U}{B}",
        &["Spider", "Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        except: CopyExceptions {
            name: Some("Superior Spider-Man".to_string()),
            power_toughness: Some((4, 4)),
            add_types: vec![],
            add_subtypes: vec!["Spider".into(), "Human".into(), "Hero".into()],
            ..Default::default()
        },
        // "That card" is the copied card, the event's object.
        then: Some(Box::new(Effect::exile(Objects::Triggering))),
    }))
}
