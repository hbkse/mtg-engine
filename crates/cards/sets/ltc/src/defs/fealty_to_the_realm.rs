use crate::helpers::*;
use crate::ids::FEALTY_TO_THE_REALM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Fealty to the Realm: Enchant creature
// When this Aura enters, you become the monarch.
// The monarch controls enchanted creature.
// Enchanted creature attacks each combat if able and can't attack you.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FEALTY_TO_THE_REALM,
        "Fealty to the Realm",
        "{4}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this Aura enters, you become the monarch."),
    )
    .with_ability(Ability::Static(StaticAbility::MonarchControlsAttached))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::cant_attack_player(Who::You),
    }))
}
