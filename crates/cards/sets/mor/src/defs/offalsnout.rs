use crate::ids::OFFALSNOUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Offalsnout: Flash
// When this creature leaves the battlefield, exile target card from a graveyard.
// Evoke {B} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OFFALSNOUT, "Offalsnout", "{2}{B}", &["Elemental"], 2, 2)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text(
                "When this creature leaves the battlefield, exile target card from a graveyard.",
            ),
        )
        .evoke("{B}")
}
