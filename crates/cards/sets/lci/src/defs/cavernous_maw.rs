use crate::helpers::*;
use crate::ids::CAVERNOUS_MAW;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cavernous Maw: {T}: Add {C}.
// {2}: This land becomes a 3/3 Elemental creature until end of turn. It's still a Cave land. Activate only if the number of other Caves you control plus the number of Cave cards in your graveyard is three or greater.
pub fn card() -> CardDefinition {
    CardDefinition::land(CAVERNOUS_MAW, "Cavernous Maw")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::permanent()
                            .you_control()
                            .subtype("Cave")
                            .other(),
                        ObjectFilter::card_in_graveyard().you_own().subtype("Cave"),
                    ])),
                    n: 3,
                }),
                ..ActivatedAbility::new(
                    vec![mana("{2}")],
                    vec![],
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".into()],
                            set_base_pt: Some((3, 3)),
                            ..Default::default()
                        }),
                    ),
                )
            })
            .with_text("{2}: This land becomes a 3/3 Elemental creature until end of turn. It's still a Cave land. Activate only if the number of other Caves you control plus the number of Cave cards in your graveyard is three or greater."),
        )
}
