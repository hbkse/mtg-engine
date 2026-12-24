use crate::helpers::*;
use crate::ids::SECRET_TUNNEL;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec, Together};

// Secret Tunnel: This land can't be blocked.
// {T}: Add {C}.
// {4}, {T}: Two target creatures you control that share a creature type can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(SECRET_TUNNEL, "Secret Tunnel")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                // Rule 601.2c: one instance of "target" taking two
                // creatures that share a creature type (205.3m).
                vec![
                    TargetSpec::creature()
                        .you_control()
                        .together(Together::Share(SharedQuality::CreatureType)),
                    TargetSpec::creature().you_control(),
                ],
                Effect::restrict(Objects::EachTarget, Restriction::CantBeBlocked),
            )
            .with_text("{4}, {T}: Two target creatures you control that share a creature type can't be blocked this turn."),
        )
}
