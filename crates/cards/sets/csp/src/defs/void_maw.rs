use crate::ids::VOID_MAW;
use mtg_engine_core::ability::{Ability, Cost, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Void Maw: Trample
// If another creature would die, exile it instead.
// Put a card exiled with this creature into its owner's graveyard: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOID_MAW, "Void Maw", "{4}{B}{B}", &["Horror"], 4, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::creature().other(),
            },
            instead: Instead::ExileWithSource(None),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::put_into_graveyard(
                    ObjectFilter::card_in_exile().exiled_with_source(),
                    1,
                )],
                vec![],
                Effect::pump_self(2, 2),
            )
            .with_text("Put a card exiled with this creature into its owner's graveyard: This creature gets +2/+2 until end of turn."),
        )
}
