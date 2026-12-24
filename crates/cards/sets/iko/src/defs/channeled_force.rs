use crate::ids::CHANNELED_FORCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Channeled Force: As an additional cost to cast this spell, discard X cards.
// Target player draws X cards. Channeled Force deals X damage to up to one target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANNELED_FORCE, "Channeled Force", "{2}{U}{R}")
        // Rules 107.3a / 601.2b / 701.9a: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![
                TargetSpec::player(),
                TargetSpec::creature_or_planeswalker().optional(),
            ],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::X,
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(1),
                    amount: Amount::X,
                },
            ]),
        )
}
