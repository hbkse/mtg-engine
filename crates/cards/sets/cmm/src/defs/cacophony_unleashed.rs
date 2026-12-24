use crate::helpers::*;
use crate::ids::CACOPHONY_UNLEASHED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Cacophony Unleashed: When this enchantment enters, if you cast it, destroy all nonenchantment creatures.
// Whenever this enchantment or another enchantment you control enters, until end of turn, this enchantment becomes a legendary 6/6 Nightmare God creature with menace and deathtouch. It's still an enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CACOPHONY_UNLEASHED, "Cacophony Unleashed", "{5}{B}{B}")
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::WasCast,
                vec![],
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().not_type(CardType::Enchantment),
                )),
            )
            .with_text("When this enchantment enters, if you cast it, destroy all nonenchantment creatures."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control()
                        .other(),
                ])),
                vec![],
                // Rule 205.1b: "It's still an enchantment."
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_supertypes: vec![Supertype::Legendary],
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Nightmare".to_string(), "God".to_string()],
                        set_base_pt: Some((6, 6)),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Menace),
                            Ability::Keyword(Keyword::Deathtouch),
                        ],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("Whenever this enchantment or another enchantment you control enters, until end of turn, this enchantment becomes a legendary 6/6 Nightmare God creature with menace and deathtouch. It's still an enchantment."),
        )
}
