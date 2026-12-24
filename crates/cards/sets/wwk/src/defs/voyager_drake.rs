use crate::ids::VOYAGER_DRAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Voyager Drake: Multikicker {U} (You may pay an additional {U} any number of times as you cast this spell.)
// Flying
// When this creature enters, up to X target creatures gain flying until end of turn, where X is the number of times this creature was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOYAGER_DRAKE, "Voyager Drake", "{3}{U}", &["Drake"], 3, 3)
        .with_ability(Ability::multikicker("{U}"))
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().up_to(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::TimesKicked,
                })],
                Effect::gain_keyword(Objects::EachTarget, Keyword::Flying),
            )
            .with_text("When this creature enters, up to X target creatures gain flying until end of turn, where X is the number of times this creature was kicked."),
        )
}
