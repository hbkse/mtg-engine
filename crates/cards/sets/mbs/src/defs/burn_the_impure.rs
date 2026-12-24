use crate::ids::BURN_THE_IMPURE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Burn the Impure: Burn the Impure deals 3 damage to target creature. If that creature has infect, Burn the Impure deals 3 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURN_THE_IMPURE, "Burn the Impure", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            // Rule 608.2h: whether it has infect, and its controller, as it
            // last existed if it died.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().with_keyword(Keyword::Infect),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(3),
                },
            ),
        ]),
    )
}
