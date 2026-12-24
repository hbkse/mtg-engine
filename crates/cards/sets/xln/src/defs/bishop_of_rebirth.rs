use crate::ids::BISHOP_OF_REBIRTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bishop of Rebirth: Vigilance
// Whenever this creature attacks, you may return target creature card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BISHOP_OF_REBIRTH,
        "Bishop of Rebirth",
        "{3}{W}{W}",
        &["Vampire", "Cleric"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_control()
                    .max_mana_value(3),
            )],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature attacks, you may return target creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
