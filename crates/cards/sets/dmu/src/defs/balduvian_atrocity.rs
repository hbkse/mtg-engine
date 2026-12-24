use crate::helpers::*;
use crate::ids::BALDUVIAN_ATROCITY;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Menace},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Balduvian Atrocity: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// Menace
// When this creature enters, if it was kicked, return target creature card with mana value 3 or less from your graveyard to the battlefield. It gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALDUVIAN_ATROCITY,
        "Balduvian Atrocity",
        "{2}{B}",
        &["Phyrexian", "Berserker"],
        2,
        3,
    )
    .with_ability(Ability::kicker("{R}"))
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }.named("entered"),
                // No duration: it has haste for as long as it's on the
                // battlefield (rule 611.2a).
                gains_keyword_indefinitely(Objects::named("entered"), Haste),
                at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
            ]),
        )
        .with_text("When this creature enters, if it was kicked, return target creature card with mana value 3 or less from your graveyard to the battlefield. It gains haste. Sacrifice it at the beginning of the next end step."),
    )
}
