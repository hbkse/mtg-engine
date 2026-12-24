use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{ManaCost, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

/// A Mutavault token: a colorless land token named Mutavault with "{T}:
/// Add {C}." and "{1}: This token becomes a 2/2 creature with all creature
/// types until end of turn. It's still a land."
pub fn token() -> CardDefinition {
    let mut c = CardDefinition::artifact_token("Mutavault", &[])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((2, 2)),
                        all_creature_types: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}: This token becomes a 2/2 creature with all creature types until end of turn. It's still a land."),
        );
    c.types = vec![CardType::Land];
    c
}
