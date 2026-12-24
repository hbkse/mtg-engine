use crate::ids::AVACYNS_JUDGMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Avacyn's Judgment: Madness {X}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
// Avacyn's Judgment deals 2 damage divided as you choose among any number of targets. If this spell's madness cost was paid, it deals X damage divided as you choose among those permanents and/or players instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AVACYNS_JUDGMENT, "Avacyn's Judgment", "{1}{R}")
        .with_ability(Ability::madness("{X}{R}"))
        .spell(
            // Rule 601.2d: the division is announced as the spell is cast.
            vec![TargetSpec::any_target().divided_amount(Amount::IfElse {
                condition: Box::new(Condition::AlternativeCostPaid(AlternativeCost::Madness)),
                then: Box::new(Amount::X),
                otherwise: Box::new(Amount::Fixed(2)),
            })],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
}
