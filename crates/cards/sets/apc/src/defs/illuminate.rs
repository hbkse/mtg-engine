use crate::ids::ILLUMINATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Illuminate: Kicker {2}{R} and/or {3}{U} (You may pay an additional {2}{R} and/or {3}{U} as you cast this spell.)
// Illuminate deals X damage to target creature. If this spell was kicked with its {2}{R} kicker, it deals X damage to that creature's controller. If this spell was kicked with its {3}{U} kicker, you draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ILLUMINATE, "Illuminate", "{X}{R}")
        .with_ability(Ability::kicker("{2}{R}"))
        .with_ability(Ability::kicker("{3}{U}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
                Effect::when(
                    Condition::KickedWith(0),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        amount: Amount::X,
                    },
                ),
                Effect::when(
                    Condition::KickedWith(1),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::X,
                    },
                ),
            ]),
        )
}
