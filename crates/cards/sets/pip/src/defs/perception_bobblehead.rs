use crate::helpers::*;
use crate::ids::PERCEPTION_BOBBLEHEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Perception Bobblehead: {T}: Add one mana of any color.
// {3}, {T}: Look at the top X cards of your library, where X is the number of Bobbleheads you control. You may cast a spell with mana value 3 or less from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let bobbleheads = count(
        ObjectFilter::permanent()
            .subtype("Bobblehead")
            .you_control(),
    );
    CardDefinition::artifact(PERCEPTION_BOBBLEHEAD, "Perception Bobblehead", "{3}").with_subtypes(&["Bobblehead"]).with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
.with_ability(
    Ability::activated(
        vec![mana("{3}"), Cost::Tap],
        vec![],
        Effect::seq(vec![
            Effect::call("looked", Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(bobbleheads) }),
            Effect::LookAt { what: Objects::named("looked"), player: PlayerRef::Controller },
            // Rules 608.2g / 716.3: the spell's mana value counts, not the
            // card's.
            Effect::may_cast(Objects::named("looked"), true).cast_mana_value_at_most(Amount::Fixed(3)),
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::card_in_library().among(Objects::named("looked"))),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
    .with_text("{3}, {T}: Look at the top X cards of your library, where X is the number of Bobbleheads you control. You may cast a spell with mana value 3 or less from among them without paying its mana cost. Put the rest on the bottom of your library in a random order."),
)
}
