use crate::helpers::*;
use crate::ids::DECREE_OF_JUSTICE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Decree of Justice: Create X 4/4 white Angel creature tokens with flying.
// Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
// When you cycle this card, you may pay {X}. If you do, create X 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DECREE_OF_JUSTICE, "Decree of Justice", "{X}{X}{2}{W}{W}")
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("scg", token_ids::ANGEL_4_4_WHITE_FLYING),
                Amount::X,
            ),
        )
        .with_ability(Ability::cycling("{2}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![],
                may_pay_x(Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("scg", token_ids::SOLDIER_1_1_WHITE),
                    Amount::X,
                )),
            )
            .with_text("When you cycle this card, you may pay {X}. If you do, create X 1/1 white Soldier creature tokens."),
        )
}
