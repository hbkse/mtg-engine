use crate::ids::DAWNFLUKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dawnfluke: Flash
// When this creature enters, prevent the next 3 damage that would be dealt to any target this turn.
// Evoke {W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAWNFLUKE, "Dawnfluke", "{3}{W}", &["Elemental"], 0, 3)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(3)),
            )
            .with_text("When this creature enters, prevent the next 3 damage that would be dealt to any target this turn."),
        )
        .evoke("{W}")
}
