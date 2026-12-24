use crate::helpers::*;
use crate::ids::MUTAVAULT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Mutavault: {T}: Add {C}.
// {1}: This land becomes a 2/2 creature with all creature types until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(MUTAVAULT, "Mutavault")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        all_creature_types: true,
                        set_base_pt: Some((2, 2)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}: This land becomes a 2/2 creature with all creature types until end of turn. It's still a land."),
        )
}
