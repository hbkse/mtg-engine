use crate::helpers::*;
use crate::ids::LAZOTEP_QUARRY;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lazotep Quarry: {T}: Add {C}.
// {T}, Sacrifice a creature: Add one mana of any color.
// {X}{2}, {T}, Sacrifice a Desert: Exile target creature card with mana value X from your graveyard. Create a token that's a copy of it, except it's a 4/4 black Zombie. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(LAZOTEP_QUARRY, "Lazotep Quarry")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeMatching(ObjectFilter::creature())],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{X}{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Desert")),
                ],
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().mana_value_amount(Amount::X),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 707.9b: not "in addition": the Zombie type and
                    // black replace its creature types and colors.
                    token_copy(
                        Objects::named("exiled"),
                        CopyExceptions {
                            power_toughness: Some((4, 4)),
                            set_colors: Some(vec![Color::Black]),
                            set_subtypes: Some(vec!["Zombie".into()]),
                            ..Default::default()
                        },
                    ),
                ]),
            )
            .with_text("{X}{2}, {T}, Sacrifice a Desert: Exile target creature card with mana value X from your graveyard. Create a token that's a copy of it, except it's a 4/4 black Zombie. Activate only as a sorcery."),
        )
}
