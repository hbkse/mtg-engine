use crate::ids::MIRROR_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::SharedQuality;
use mtg_engine_core::target::TargetSpec;

// Mirror Golem: Imprint — When this creature enters, you may exile target card from a graveyard.
// This creature has protection from each of the exiled card's card types. (Artifact, battle, creature, enchantment, instant, kindred, land, planeswalker, and sorcery are card types.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRROR_GOLEM, "Mirror Golem", "{6}", &["Golem"], 3, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::Optional {
                    effect: Box::new(Effect::ExileWithSource(Objects::Target(0))),
                },
            )
            .with_text(
                "Imprint — When this creature enters, you may exile target card from a graveyard.",
            ),
        )
        // Rule 702.16: every card type at once ("each of the exiled card's card
        // types"): what shares one with the card is what it's protected from.
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).shares(
                SharedQuality::CardType,
                ObjectFilter::card_in_exile().exiled_with_source(),
            ),
        ))
}
