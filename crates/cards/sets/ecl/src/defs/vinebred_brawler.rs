use crate::ids::VINEBRED_BRAWLER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vinebred Brawler: This creature must be blocked if able.
// Whenever this creature attacks, another target Elf you control gets +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINEBRED_BRAWLER,
        "Vinebred Brawler",
        "{2}{G}",
        &["Elf", "Berserker"],
        4,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Elf")
                    .other(),
            )],
            Effect::pump(0, 2, 1),
        )
        .with_text("Whenever this creature attacks, another target Elf you control gets +2/+1 until end of turn."),
    )
}
