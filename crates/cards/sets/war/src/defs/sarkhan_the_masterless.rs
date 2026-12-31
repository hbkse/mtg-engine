use crate::helpers::*;
use crate::ids::SARKHAN_THE_MASTERLESS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Sarkhan the Masterless: Whenever a creature attacks you or a planeswalker you control, each Dragon you control deals 1 damage to that creature.
// +1: Until end of turn, each planeswalker you control becomes a 4/4 red Dragon creature and gains flying.
// −3: Create a 4/4 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SARKHAN_THE_MASTERLESS, "Sarkhan the Masterless", "{3}{R}{R}", "Sarkhan", 5).legendary()
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
                vec![],
                Effect::DealDamage {
                    from: Objects::Matching(
                        ObjectFilter::permanent().subtype("Dragon").you_control(),
                    ),
                    to: DamageTo::That(That::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature attacks you or a planeswalker you control, each Dragon you control deals 1 damage to that creature."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::until_end_of_turn(
                    Objects::Matching(planeswalkers_you_control()),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        // Rule 205.1a: a creature, no longer a planeswalker.
                        set_types: Some(vec![CardType::Creature]),
                        set_subtypes: Some(vec!["Dragon".into()]),
                        set_colors: Some(vec![Color::Red]),
                        set_base_pt: Some((4, 4)),
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("+1: Until end of turn, each planeswalker you control becomes a 4/4 red Dragon creature and gains flying."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::create_tokens(token("war", token_ids::DRAGON_4_4_RED_FLYING), 1),
            )
            .with_text("−3: Create a 4/4 red Dragon creature token with flying."),
        )
}
