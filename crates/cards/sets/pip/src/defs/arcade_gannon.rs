use crate::helpers::*;
use crate::ids::ARCADE_GANNON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arcade Gannon: {T}: Draw a card, then discard a card. Put a quest counter on Arcade Gannon.
// For Auld Lang Syne — Once during each of your turns, you may cast an artifact or Human spell from your graveyard with mana value less than or equal to the number of quest counters on Arcade Gannon.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCADE_GANNON,
        "Arcade Gannon",
        "{2}{W}{U}",
        &["Human", "Doctor"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                discard(1),
                put_counters(Objects::This, named("quest"), 1),
            ]),
        )
        .with_text("{T}: Draw a card, then discard a card. Put a quest counter on Arcade Gannon."),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .any_of(vec![
                ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
                ObjectFilter::card_in_graveyard().subtype("Human"),
            ])
            .max_mana_value_amount(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("quest")),
            }),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
