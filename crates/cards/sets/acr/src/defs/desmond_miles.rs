use crate::ids::DESMOND_MILES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Desmond Miles: Menace
// Desmond Miles gets +1/+0 for each other Assassin you control and each Assassin card in your graveyard.
// Whenever Desmond Miles deals combat damage to a player, surveil X, where X is the amount of damage it dealt to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DESMOND_MILES, "Desmond Miles", "{1}{B}", &["Human", "Assassin"], 1, 3)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::permanent()
                        .subtype("Assassin")
                        .you_control()
                        .other(),
                    ObjectFilter::card_in_graveyard()
                        .subtype("Assassin")
                        .you_own(),
                ])),
                what: Aggregate::Count,
            },
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::Surveil(Amount::EventAmount),
            )
            .with_text("Whenever Desmond Miles deals combat damage to a player, surveil X, where X is the amount of damage it dealt to that player."),
        )
}
