use crate::ids::COMMAND_THE_DREADHORDE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Command the Dreadhorde: Choose any number of target creature and/or planeswalker cards in graveyards. Command the Dreadhorde deals damage to you equal to the total mana value of those cards. Put them onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        COMMAND_THE_DREADHORDE,
        "Command the Dreadhorde",
        "{4}{B}{B}",
    )
    .spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Creature, CardType::Planeswalker]),
            )
            .any_number(),
        ],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Aggregate {
                    over: Objects::EachTarget,
                    what: Aggregate::TotalManaValue,
                },
            },
            Effect::put_onto_battlefield(Objects::EachTarget),
        ]),
    )
}
