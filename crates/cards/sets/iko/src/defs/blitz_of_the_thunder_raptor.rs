use crate::helpers::*;
use crate::ids::BLITZ_OF_THE_THUNDER_RAPTOR;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blitz of the Thunder-Raptor: Blitz of the Thunder-Raptor deals damage to target creature or planeswalker equal to the number of instant and sorcery cards in your graveyard. If that creature or planeswalker would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        BLITZ_OF_THE_THUNDER_RAPTOR,
        "Blitz of the Thunder-Raptor",
        "{1}{R}",
    )
    .spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            exile_instead_of_dying(0),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[CardType::Instant, CardType::Sorcery]),
                ),
            },
        ]),
    )
}
