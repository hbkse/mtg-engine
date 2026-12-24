use crate::helpers::*;
use crate::ids::WEATHERSEED_TOTEM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Weatherseed Totem: {T}: Add {G}.
// {2}{G}{G}{G}: This artifact becomes a 5/3 green Treefolk artifact creature with trample until end of turn.
// When this artifact is put into a graveyard from the battlefield, if it was a creature, return this card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WEATHERSEED_TOTEM, "Weatherseed Totem", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}{G}{G}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Treefolk".to_string()]),
                        set_colors: Some(vec![Color::Green]),
                        set_base_pt: Some((5, 3)),
                        add_abilities: vec![Ability::Keyword(Keyword::Trample)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{2}{G}{G}{G}: This artifact becomes a 5/3 green Treefolk artifact creature with trample until end of turn."),
        )
        // Rule 603.10a: "if it was a creature" is judged as it last existed on
        // the battlefield, which is what "dies" (a creature put into a
        // graveyard from the battlefield) looks at.
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self().with_type(CardType::Creature)),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, if it was a creature, return this card to its owner's hand."),
        )
}
