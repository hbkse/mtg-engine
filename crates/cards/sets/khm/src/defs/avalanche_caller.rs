use crate::helpers::*;
use crate::ids::AVALANCHE_CALLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avalanche Caller: {2}: Target snow land you control becomes a 4/4 Elemental creature with hexproof and haste until end of turn. It's still a land. (A creature with hexproof can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVALANCHE_CALLER,
        "Avalanche Caller",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Snow)
                    .you_control(),
            )],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: strings(&["Elemental"]),
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                ),
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("{2}: Target snow land you control becomes a 4/4 Elemental creature with hexproof and haste until end of turn. It's still a land."),
    )
}
