use crate::helpers::*;
use crate::ids::SILUMGAR_SPELL_EATER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silumgar Spell-Eater: Megamorph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, counter target spell unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILUMGAR_SPELL_EATER, "Silumgar Spell-Eater", "{2}{U}", &["Snake", "Wizard"], 2, 3)

    .with_ability(Ability::megamorph("{4}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana { mana: cost("{3}"), life: 0 },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text("When this creature is turned face up, counter target spell unless its controller pays {3}."),
    )
}
