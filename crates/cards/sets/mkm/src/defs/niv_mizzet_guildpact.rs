use crate::ids::NIV_MIZZET_GUILDPACT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Niv-Mizzet, Guildpact: Flying, hexproof from multicolored
// Whenever Niv-Mizzet deals combat damage to a player, it deals X damage to any target, target player draws X cards, and you gain X life, where X is the number of different color pairs among permanents you control that are exactly two colors.
pub fn card() -> CardDefinition {
    // "The number of different color pairs among permanents you control
    // that are exactly two colors" (rule 105.5).
    let x = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::DistinctColorPairs,
    };
    CardDefinition::creature(
        NIV_MIZZET_GUILDPACT,
        "Niv-Mizzet, Guildpact",
        "{W}{U}{B}{R}{G}",
        &["Dragon", "Avatar"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::HexproofFrom(ObjectFilter::in_zone(FilterZone::Any).multicolored()))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::any_target(), TargetSpec::player().separate_word()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: x(),
                },
                Effect::DrawCards {
                    player: PlayerRef::Target(1),
                    count: x(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: x(),
                },
            ]),
        )
        .with_text("Whenever Niv-Mizzet deals combat damage to a player, it deals X damage to any target, target player draws X cards, and you gain X life, where X is the number of different color pairs among permanents you control that are exactly two colors."),
    )
}
