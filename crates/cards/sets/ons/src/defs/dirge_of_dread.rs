use crate::helpers::*;
use crate::ids::DIRGE_OF_DREAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dirge of Dread: All creatures gain fear until end of turn. (They can't be blocked except by artifact creatures and/or black creatures.)
// Cycling {1}{B} ({1}{B}, Discard this card: Draw a card.)
// When you cycle this card, you may have target creature gain fear until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIRGE_OF_DREAD, "Dirge of Dread", "{2}{B}")
        .spell(
            vec![],
            Effect::gain_keyword(Objects::Matching(ObjectFilter::creature()), Keyword::Fear),
        )
        .with_ability(Ability::cycling("{1}{B}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::creature()],
                may(Effect::gain_keyword(Objects::Target(0), Keyword::Fear)),
            )
            .with_text("When you cycle this card, you may have target creature gain fear until end of turn."),
        )
}
