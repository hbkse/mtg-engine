use crate::ids::U_S_S_RELIANT_FROM_HELLS_HEART;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// U.S.S. Reliant, From Hell's Heart: Whenever U.S.S. Reliant enters or deals combat damage to a player, return target creature card with mana value 4 or less from your graveyard to the battlefield with a finality counter on it.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 10+.)
// 10+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_RELIANT_FROM_HELLS_HEART,
        "U.S.S. Reliant, From Hell's Heart",
        "{2}{B}{B}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(4, 3)
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::this_deals_combat_damage_to_player(),
            ]),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature)
                    .max_mana_value(4),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                under: None,
                attached_to: None,
            },
        )
        .with_text("Whenever U.S.S. Reliant enters or deals combat damage to a player, return target creature card with mana value 4 or less from your graveyard to the battlefield with a finality counter on it."),
    )
    .with_ability(Ability::station())
    .station_symbol(10, vec![Ability::Keyword(Keyword::Flying)], true)
}
