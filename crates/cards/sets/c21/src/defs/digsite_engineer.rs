use crate::helpers::*;
use crate::ids::DIGSITE_ENGINEER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Digsite Engineer: Whenever you cast an artifact spell, you may pay {2}. If you do, create a 0/0 colorless Construct artifact creature token with "This token gets +1/+1 for each artifact you control."
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIGSITE_ENGINEER, "Digsite Engineer", "{2}{W}", &["Dwarf", "Artificer"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::create_tokens(
                        token("c21", token_ids::CONSTRUCT_0_0_COLORLESS),
                        1,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you cast an artifact spell, you may pay {2}. If you do, create a 0/0 colorless Construct artifact creature token with \"This token gets +1/+1 for each artifact you control.\""),
        )
}
