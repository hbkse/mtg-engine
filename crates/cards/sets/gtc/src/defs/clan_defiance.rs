use crate::ids::CLAN_DEFIANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Clan Defiance: Choose one or more —
// • Clan Defiance deals X damage to target creature with flying.
// • Clan Defiance deals X damage to target creature without flying.
// • Clan Defiance deals X damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    let damage = |to: DamageTo| Effect::DealDamage {
        from: Objects::This,
        to,
        amount: Amount::X,
    };
    CardDefinition::sorcery(CLAN_DEFIANCE, "Clan Defiance", "{X}{R}{G}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().with_keyword(Keyword::Flying),
                    )],
                    damage(DamageTo::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().without_keyword(Keyword::Flying),
                    )],
                    damage(DamageTo::Target(0)),
                ),
                (
                    vec![TargetSpec::player_or_planeswalker()],
                    damage(DamageTo::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
