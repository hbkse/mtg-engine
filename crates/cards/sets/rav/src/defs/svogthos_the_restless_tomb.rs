use crate::helpers::*;
use crate::ids::SVOGTHOS_THE_RESTLESS_TOMB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::state::*;

// Svogthos, the Restless Tomb: {T}: Add {C}.
// {3}{B}{G}: Until end of turn, this land becomes a black and green Plant Zombie creature with "This creature's power and toughness are each equal to the number of creature cards in your graveyard." It's still a land.
pub fn card() -> CardDefinition {
    let creature_cards = || count(creature_card_in_your_graveyard());
    CardDefinition::land(SVOGTHOS_THE_RESTLESS_TOMB, "Svogthos, the Restless Tomb")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}{G}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Plant".into(), "Zombie".into()],
                        set_colors: Some(vec![Color::Black, Color::Green]),
                        add_abilities: vec![Ability::Static(
                            StaticAbility::CharacteristicPowerToughness {
                                power: creature_cards(),
                                toughness: creature_cards(),
                            },
                        )],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{3}{B}{G}: Until end of turn, this land becomes a black and green Plant Zombie creature with \"This creature's power and toughness are each equal to the number of creature cards in your graveyard.\" It's still a land."),
        )
}
