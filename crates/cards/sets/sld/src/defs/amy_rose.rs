use crate::ids::AMY_ROSE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Amy Rose: Haste
// Whenever Amy Rose attacks, attach up to one target Equipment to her. Then up to one other target attacking creature gets +X/+0 until end of turn, where X is Amy Rose's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMY_ROSE, "Amy Rose", "{2}{R}{W}", &["Hedgehog", "Warrior"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![
                    TargetSpec::object(ObjectFilter::permanent().subtype("Equipment")).optional(),
                    TargetSpec::object(ObjectFilter::creature().attacking().other())
                        .optional()
                        .different_from_target(0),
                ],
                Effect::seq(vec![
                    Effect::Attach { what: Objects::Target(0), to: Objects::This },
                    // Rule 608.2h: her power once the Equipment is attached.
                    Effect::Pump {
                        what: Objects::Target(1),
                        power: Amount::Quantity { of: Objects::This, what: Quantity::Power },
                        toughness: Amount::Fixed(0),
                    },
                ]),
            )
            .with_text("Whenever Amy Rose attacks, attach up to one target Equipment to her. Then up to one other target attacking creature gets +X/+0 until end of turn, where X is Amy Rose's power."),
        )
}
