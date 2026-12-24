use crate::helpers::*;
use crate::ids::SPELLWEAVER_HELIX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Spellweaver Helix: Imprint — When this artifact enters, you may exile two target sorcery cards from a single graveyard.
// Whenever a player casts a card, if it has the same name as one of the cards exiled with this artifact, you may copy the other. If you do, you may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    // "One of the cards exiled with this artifact", with that card's name or
    // another one (rule 201.2).
    let exiled = || ObjectFilter::card_in_exile().exiled_with_source();
    let with_its_name = || exiled().same_name_as(Objects::Triggering);
    let copy = |what: Objects| Effect::Optional {
        effect: Box::new(Effect::cast_copy_of(what, true)),
    };
    CardDefinition::artifact(SPELLWEAVER_HELIX, "Spellweaver Helix", "{3}")
.with_ability(Ability::triggered(Trigger::this_enters(),
    vec![
        TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Sorcery)),
        TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Sorcery)).same_zone_as(0),
    ],
    Effect::Optional { effect: Box::new(Effect::ExileWithSource(Objects::EachTarget)) },
).with_text("Imprint — When this artifact enters, you may exile two target sorcery cards from a single graveyard."))
.with_ability(Ability::triggered_if(
    Trigger::casts(Who::Any, ObjectFilter::spell().represented_by_card()),
    Condition::AmountAtLeast { amount: count(with_its_name()), n: 1 },
    vec![],
    Effect::if_else(
        // Both have its name: the other is either of them.
        Condition::AmountAtLeast { amount: count(with_its_name()), n: 2 },
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: with_its_name(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("other"),
            copy(Objects::named("other")),
        ]),
        copy(Objects::Matching(exiled().other_than(Objects::Matching(with_its_name())))),
    ),
).with_text("Whenever a player casts a card, if it has the same name as one of the cards exiled with this artifact, you may copy the other. If you do, you may cast the copy without paying its mana cost."))
}
