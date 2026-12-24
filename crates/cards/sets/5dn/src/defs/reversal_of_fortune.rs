use crate::ids::REVERSAL_OF_FORTUNE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Reversal of Fortune: Target opponent reveals their hand. You may copy an instant or sorcery card in it. If you do, you may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVERSAL_OF_FORTUNE, "Reversal of Fortune", "{4}{R}{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand().controlled_by_target(0),
            )),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                min: 0,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("chosen"),
            // Rule 707.12: the copy is cast as this resolves.
            Effect::Optional {
                effect: Box::new(Effect::cast_copy_of(Objects::named("chosen"), true)),
            },
        ]),
    )
}
