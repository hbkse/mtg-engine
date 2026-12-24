use crate::ids::ORISS_SAMITE_GUARDIAN;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oriss, Samite Guardian: {T}: Prevent all damage that would be dealt to target creature this turn.
// Grandeur — Discard another card named Oriss, Samite Guardian: Target player can't cast spells this turn, and creatures that player controls can't attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORISS_SAMITE_GUARDIAN,
        "Oriss, Samite Guardian",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Target(0)).effect(),
        )
        .with_text("{T}: Prevent all damage that would be dealt to target creature this turn."),
    )
    .with_ability(
        // The other card is in hand, so it's never this permanent.
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().named("Oriss, Samite Guardian"),
            )],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::player_gets(
                    PlayerRef::Target(0),
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell(),
                        casters: Who::You,
                    },
                ),
                Effect::player_gets(
                    PlayerRef::Target(0),
                    StaticAbility::Restriction {
                        filter: ObjectFilter::creature().you_control(),
                        restriction: Restriction::CantAttack,
                    },
                ),
            ]),
        )
        .with_text("Grandeur — Discard another card named Oriss, Samite Guardian: Target player can't cast spells this turn, and creatures that player controls can't attack this turn."),
    )
}
