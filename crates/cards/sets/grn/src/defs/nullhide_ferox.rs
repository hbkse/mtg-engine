use crate::helpers::*;
use crate::ids::NULLHIDE_FEROX;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Activator, Instead, Keyword::Hexproof, ProposedEvent, StaticAbility,
    Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Nullhide Ferox: Hexproof
// You can't cast noncreature spells.
// {2}: This creature loses all abilities until end of turn. Any player may activate this ability.
// If a spell or ability an opponent controls causes you to discard this card, put it onto the battlefield instead of putting it into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NULLHIDE_FEROX,
        "Nullhide Ferox",
        "{2}{G}{G}",
        &["Beast"],
        6,
        6,
    )
    .with_keywords(&[Hexproof])
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: noncreature_spell(),
        casters: Who::You,
    }))
    .with_ability(
        // Rule 602.1b: any player may activate it.
        Ability::Activated(ActivatedAbility {
            activator: Activator::AnyPlayer,
            ..ActivatedAbility::new(
                vec![mana("{2}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_abilities: true,
                        ..Default::default()
                    }),
                ),
            )
        })
        .with_text("{2}: This creature loses all abilities until end of turn. Any player may activate this ability."),
    )
    // Rule 614.1a: a replacement effect that works from the hand.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Discarded {
            what: ObjectFilter::attached_self(),
            by_opponent: true,
        },
        instead: Instead::PutOntoBattlefield,
    }))
}
