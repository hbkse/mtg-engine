use crate::helpers::*;
use crate::ids::EXTUS_ORIQ_OVERLORD_AWAKEN_THE_BLOOD_AVATAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Extus, Oriq Overlord: Double strike
// Magecraft — Whenever you cast or copy an instant or sorcery spell, return target nonlegendary creature card from your graveyard to your hand.
// // Awaken the Blood Avatar: As an additional cost to cast this spell, you may sacrifice any number of creatures. This spell costs {2} less to cast for each creature sacrificed this way.
// Each opponent sacrifices a creature of their choice. Create a 3/6 black and red Avatar creature token with haste and "Whenever this token attacks, it deals 3 damage to each opponent."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXTUS_ORIQ_OVERLORD_AWAKEN_THE_BLOOD_AVATAR,
        "Extus, Oriq Overlord",
        "{1}{W}{B}{B}",
        &["Human", "Warlock"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .not_supertype(Supertype::Legendary),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, return target nonlegendary creature card from your graveyard to your hand."),
    )
    .with_modal_back_face(
        CardDefinition::sorcery(
            EXTUS_ORIQ_OVERLORD_AWAKEN_THE_BLOOD_AVATAR,
            "Awaken the Blood Avatar",
            "{6}{B}{R}",
        )
        // Rules 601.2b / 601.2f: the sacrifices announced reduce the total cost.
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
            creatures_you_control(),
            0,
        )))
        .with_ability(Ability::CostsLessBy(Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::PaidForCost,
                what: Aggregate::Count,
            }),
            2,
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                Effect::create_tokens(token("stx", token_ids::AVATAR_3_6_BLACK_RED), 1),
            ]),
        ),
    )
}
