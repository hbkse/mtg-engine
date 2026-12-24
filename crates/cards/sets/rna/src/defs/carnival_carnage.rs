use crate::helpers::*;
use crate::ids::CARNIVAL_CARNAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Carnival // Carnage
// Carnival ({B/R}, Instant): Carnival deals 1 damage to target creature or planeswalker and 1 damage to that permanent's controller.
// Carnage ({2}{B}{R}, Sorcery): Carnage deals 3 damage to target opponent. That player discards two cards.
pub fn card() -> CardDefinition {
    let id = CARNIVAL_CARNAGE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Carnival", "{B/R}").spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Target(0),
                    DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                ]),
                amount: Amount::Fixed(1),
            },
        ),
        CardDefinition::sorcery(id, "Carnage", "{2}{B}{R}").spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Target(0)),
                    amount: Amount::Fixed(3),
                },
                discard_for(2, PlayerRef::Target(0)),
            ]),
        ),
    )
}
