use crate::ids::HAZE_FROG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Haze Frog: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, prevent all combat damage that other creatures would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAZE_FROG, "Haze Frog", "{3}{G}{G}", &["Frog"], 2, 1)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rules 615.9 / 611.2c: judged as each creature would deal
                // the damage, creatures arriving later included; "other"
                // than this Frog.
                DamageShield {
                    any_recipient: true,
                    ..DamageShield::to(DamageTo::Several(vec![]))
                }
                .combat()
                .from_sources(ObjectFilter::creature().other())
                .effect(),
            )
            .with_text("When this creature enters, prevent all combat damage that other creatures would deal this turn."),
        )
}
