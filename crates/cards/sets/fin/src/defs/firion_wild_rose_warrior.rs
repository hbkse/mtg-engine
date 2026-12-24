use crate::ids::FIRION_WILD_ROSE_WARRIOR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::Haste, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Firion, Wild Rose Warrior: Equipped creatures you control have haste.
// Whenever a nontoken Equipment you control enters, create a token that's a copy of it, except it has "This Equipment's equip abilities cost {2} less to activate." Sacrifice that token at the beginning of the next upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRION_WILD_ROSE_WARRIOR,
        "Firion, Wild Rose Warrior",
        "{2}{R}",
        &["Human", "Rebel", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control().equipped(true),
        Haste,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Equipment")
                    .you_control()
                    .token(false),
            ),
            vec![],
            Effect::seq(vec![
                // Rules 707.2 / 707.9a: a copy of the entering Equipment
                // that also has the ability.
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::Triggering,
                    count: 1.into(),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        add_abilities: vec![Ability::Static(
                            StaticAbility::EquipCostReduction {
                                targeting: None,
                                equipment: Some(ObjectFilter::permanent().this()),
                                amount: 2,
                            },
                        )],
                        ..Default::default()
                    },
                    tapped: false,
}.named("created"),
                // Rule 603.7c: the token follows the entering Equipment in
                // the delayed ability's objects.
                Effect::delayed(DelayedAt::NextUpkeep, Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("Whenever a nontoken Equipment you control enters, create a token that's a copy of it, except it has \"This Equipment's equip abilities cost {2} less to activate.\" Sacrifice that token at the beginning of the next upkeep."),
    )
}
