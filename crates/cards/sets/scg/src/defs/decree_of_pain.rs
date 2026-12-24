use crate::helpers::*;
use crate::ids::DECREE_OF_PAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Decree of Pain: Destroy all creatures. They can't be regenerated. Draw a card for each creature destroyed this way.
// Cycling {3}{B}{B} ({3}{B}{B}, Discard this card: Draw a card.)
// When you cycle this card, all creatures get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DECREE_OF_PAIN, "Decree of Pain", "{6}{B}{B}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature()))
                    .named("destroyed"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("destroyed"),
                },
            ]),
        )
        .with_ability(Ability::cycling("{3}{B}{B}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![],
                Effect::pump(Objects::Matching(ObjectFilter::creature()), -2, -2),
            )
            .with_text("When you cycle this card, all creatures get -2/-2 until end of turn."),
        )
}
