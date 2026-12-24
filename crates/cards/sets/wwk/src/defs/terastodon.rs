use crate::helpers::*;
use crate::ids::TERASTODON;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::*;

// Terastodon: When this creature enters, you may destroy up to three target noncreature permanents. For each permanent put into a graveyard this way, its controller creates a 3/3 green Elephant creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TERASTODON, "Terastodon", "{6}{G}{G}", &["Elephant"], 9, 9).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Creature),
            )
            .up_to(Amount::Fixed(3))],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Destroy(Objects::EachTarget),
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::create_tokens_for(
                            PlayerRef::ThatPlayer,
                            token("wwk", token_ids::ELEPHANT_3_3_GREEN),
                            Amount::CountEvents {
                                event: EventFilter::new(EventKind::ZoneChange)
                                    .from(FilterZone::Battlefield)
                                    .to(FilterZone::Graveyard)
                                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                                window: Window::ThisResolution,
                            },
                        )),
                    },
                ])),
            },
        )
        .with_text("When this creature enters, you may destroy up to three target noncreature permanents. For each permanent put into a graveyard this way, its controller creates a 3/3 green Elephant creature token."),
    )
}
