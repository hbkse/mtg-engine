use crate::helpers::*;
use crate::ids::FACELESS_HAVEN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Faceless Haven: {T}: Add {C}.
// {S}{S}{S}: This land becomes a 4/3 creature with vigilance and all creature types until end of turn. It's still a land. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::land(FACELESS_HAVEN, "Faceless Haven")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{S}{S}{S}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        all_creature_types: true,
                        set_base_pt: Some((4, 3)),
                        add_abilities: vec![Ability::Keyword(Vigilance)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{S}{S}{S}: This land becomes a 4/3 creature with vigilance and all creature types until end of turn. It's still a land."),
        )
}
