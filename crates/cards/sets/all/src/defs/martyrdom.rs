use crate::helpers::*;
use crate::ids::MARTYRDOM;
use mtg_engine_core::ability::{Ability, Activator};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Martyrdom: Until end of turn, target creature you control gains "{0}: The next 1 damage that would be dealt to target creature, planeswalker, or player this turn is dealt to this creature instead." Only you may activate this ability.
pub fn card() -> CardDefinition {
    // Not a battle.
    let recipient = TargetSpec::with_filter(TargetFilter::AnyOf(vec![
        TargetFilter::Player(ControllerFilter::Any),
        TargetFilter::Object(
            ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Planeswalker]),
        ),
    ]));
    CardDefinition::instant(MARTYRDOM, "Martyrdom", "{1}{W}{W}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::gain_ability(
            Objects::Target(0),
            Ability::activated(
                vec![mana("{0}")],
                vec![recipient],
                DamageShield::to(DamageTo::Target(0))
                    .next(Amount::Fixed(1))
                    .redirect_to(DamageTo::Each(ObjectFilter::attached_self()))
                    .effect(),
            )
            .activated_by(Activator::Player(PlayerRef::ControllerOfGranter))
            .with_text("{0}: The next 1 damage that would be dealt to target creature, planeswalker, or player this turn is dealt to this creature instead."),
        ),
    )
}
