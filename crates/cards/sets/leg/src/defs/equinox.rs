use crate::ids::EQUINOX;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Equinox: Enchant land
// Enchanted land has "{T}: Counter target spell if it would destroy a land you control."
pub fn card() -> CardDefinition {
    // The rulings: the spell itself, not a state-based action (damage to an
    // animated land) or a trigger, if it resolved right then, and not only
    // if someone chooses something or by chance.
    let destroys_your_land = Condition::WouldResolvingCause {
        spell: Objects::Target(0),
        event: Box::new(
            EventFilter::new(EventKind::Destroyed)
                .object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )
                .with(EventPredicate::CauseControlledBy(Who::Any)),
        ),
    };
    CardDefinition::aura(
        EQUINOX,
        "Equinox",
        "{W}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::spell()],
                Effect::when(destroys_your_land, Effect::counter(0)),
            )
            .with_text("{T}: Counter target spell if it would destroy a land you control."),
        ),
    }))
}
