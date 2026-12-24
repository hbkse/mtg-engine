use crate::ids::DEBTORS_PULPIT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Debtor's Pulpit: Enchant land
// Enchanted land has "{T}: Tap target creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEBTORS_PULPIT,
        "Debtor's Pulpit",
        "{4}{W}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{T}: Tap target creature."),
        ),
    }))
}
